//! Declared traffic: the registration that resolves a name, and the dispatch
//! the export glue enters on every arrival.
//!
//! Nothing here is public. A handler is registered through the payload type it
//! is written against — [`SignalSpec::observe`](crate::protocol::SignalSpec::observe)
//! for an announcement, [`RequestSpec::respond`](crate::protocol::RequestSpec::respond)
//! for a question — and both doors land in this file. Registering resolves the
//! declared name into the compact id the session numbered it with, subscribes
//! where a signal was observed, and puts the handler in the table
//! [`dispatch_signal`] and [`dispatch_request`] look up.

use crate::context::Context;
use crate::error::{Refusal, Result};
use crate::ids::{RequestId, SignalId, SourceId};
use crate::protocol::{self, RequestSpec, SignalSpec, resolved};
use crate::server::player::Player;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

type BoxFut<T> = Pin<Box<dyn Future<Output = T>>>;
type SignalHandler = Rc<dyn Fn(Context, SourceId, Vec<u8>) -> BoxFut<()>>;
type RequestHandler = Rc<dyn Fn(Context, Player, Vec<u8>) -> BoxFut<Result<Vec<u8>, Refusal>>>;

#[derive(Default)]
struct Tables {
    signals: HashMap<SignalId, SignalHandler>,
    requests: HashMap<RequestId, RequestHandler>,
    warned: HashSet<(SignalId, SourceId)>,
}

crate::state! {
    static TABLES: Tables = Tables::default();
}

pub(crate) fn observe<P, F, Fut>(handler: F)
where
    P: SignalSpec,
    F: Fn(Context, SourceId, P) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    let name = P::NAME;
    // Resolved and subscribed before anything is built, so a name this session
    // does not carry costs no allocation and reports at the registration.
    let id = match resolved::signal(name)
        .and_then(|id| super::signal::subscribe(id, name).map(|()| id))
    {
        Ok(id) => id,
        Err(e) => {
            log::error!("signal '{name}' is not observed: {}", e.message());
            return;
        }
    };
    let handler = Rc::new(handler);
    let dispatch: SignalHandler = Rc::new(move |context, source, bytes| {
        let handler = Rc::clone(&handler);
        Box::pin(async move {
            match protocol::decode::<P>(&bytes) {
                Ok(payload) => handler(context, source, payload).await,
                Err(e) => log::warn!("signal {name} dropped: {}", e.message()),
            }
        })
    });
    let replaced = TABLES.with_borrow_mut(|t| t.signals.insert(id, dispatch));
    if replaced.is_some() {
        log::debug!("signal '{name}' is now heard by the handler registered last");
    }
}

pub(crate) fn respond<R, F, Fut>(handler: F)
where
    R: RequestSpec,
    F: Fn(Context, Player, R) -> Fut + 'static,
    Fut: Future<Output = Result<R::Response, Refusal>> + 'static,
{
    let name = R::NAME;
    let id = match resolved::request(name) {
        Ok(id) => id,
        Err(e) => {
            log::error!("request '{name}' is not answered: {}", e.message());
            return;
        }
    };
    let handler = Rc::new(handler);
    let dispatch: RequestHandler = Rc::new(move |context, caller, bytes| {
        let handler = Rc::clone(&handler);
        Box::pin(async move {
            let request = protocol::decode_refusing::<R>(&bytes)?;
            let answer = handler(context, caller, request).await?;
            Ok(protocol::encode(&answer))
        })
    });
    let replaced = TABLES.with_borrow_mut(|t| t.requests.insert(id, dispatch));
    if replaced.is_some() {
        log::debug!("request '{name}' is now answered by the handler registered last");
    }
}

pub(crate) async fn dispatch_signal(
    context: Context,
    id: SignalId,
    source: SourceId,
    payload: Vec<u8>,
) {
    let handler = TABLES.with_borrow_mut(|t| t.signals.get(&id).map(Rc::clone));
    match handler {
        Some(h) => h(context, source, payload).await,
        None => {
            // Deduped per (signal, source): a hostile raiser repeating an
            // unobserved signal cannot flood the log.
            let fresh = TABLES.with_borrow_mut(|t| t.warned.insert((id, source)));
            if fresh {
                log::warn!("no handler observes signal {id} raised by source {source}");
            }
        }
    }
}

pub(crate) async fn dispatch_request(
    context: Context,
    caller: Player,
    id: RequestId,
    payload: Vec<u8>,
) -> Result<Vec<u8>, Refusal> {
    let handler = TABLES.with_borrow_mut(|t| t.requests.get(&id).map(Rc::clone));
    match handler {
        Some(h) => h(context, caller, payload).await,
        None => Err(Refusal::Unknown {
            message: format!("no handler answers request {id}"),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{EventId, SessionId, Tick};
    use crate::testing::{FakePlayer, block_on};
    use std::cell::RefCell;

    mod protocol {
        ironlark_macros::declares!("doctest/mod.toml");
    }

    fn protocol_bytes<T: prost::Message>(value: &T) -> Vec<u8> {
        crate::protocol::encode(value)
    }

    fn caller() -> Player {
        FakePlayer::new(SessionId::new(7), "Ada").into_player()
    }

    fn context() -> Context {
        Context {
            id: EventId::new(11),
            raised_at: Tick::new(4),
            now: Tick::new(4),
        }
    }

    fn answer_open(force: u32) -> Result<Vec<u8>, Refusal> {
        let Ok(id) = resolved::request(<protocol::OpenRequest as RequestSpec>::NAME) else {
            panic!("the native resolve cannot fail");
        };
        block_on(dispatch_request(
            context(),
            caller(),
            id,
            protocol_bytes(&protocol::OpenRequest { force }),
        ))
    }

    #[test]
    fn an_unknown_request_is_a_refusal_not_a_panic() {
        let out = block_on(dispatch_request(
            context(),
            caller(),
            RequestId::new(9999),
            Vec::new(),
        ));
        assert!(matches!(out, Err(Refusal::Unknown { .. })));
    }

    #[test]
    fn a_second_registration_replaces_the_handler_and_reads_the_request() {
        protocol::OpenRequest::respond(
            |_, _, _ask| async move { Ok(protocol::Latch { open: false }) },
        );
        protocol::OpenRequest::respond(|_, _, ask| async move {
            Ok(protocol::Latch {
                open: ask.force > 0,
            })
        });
        let Ok(answer) = answer_open(3) else {
            panic!("the handler answers");
        };
        let Ok(latch) = crate::protocol::decode::<protocol::Latch>(&answer) else {
            panic!("the answer decodes");
        };
        assert!(latch.open, "the handler registered last is the live one");
    }

    #[test]
    fn signals_dispatch_and_unobserved_ones_warn_once_per_source() {
        crate::testing::install_logger();
        let seen = Rc::new(RefCell::new(Vec::new()));
        let record = Rc::clone(&seen);
        protocol::Latch::observe(move |_context, _source, latch| {
            let record = Rc::clone(&record);
            async move {
                record.borrow_mut().push(latch.open);
            }
        });
        let Ok(id) = resolved::signal(<protocol::Latch as SignalSpec>::NAME) else {
            panic!("the native resolve cannot fail");
        };
        let source = SourceId::new(3);
        block_on(dispatch_signal(
            context(),
            id,
            source,
            protocol_bytes(&protocol::Latch { open: true }),
        ));
        assert_eq!(
            *seen.borrow(),
            vec![true],
            "the observer ran once and got an open latch"
        );

        crate::testing::take_logs();
        let stranger = SignalId::new(9999);
        block_on(dispatch_signal(context(), stranger, source, Vec::new()));
        block_on(dispatch_signal(context(), stranger, source, Vec::new()));
        let warns = crate::testing::take_logs();
        assert_eq!(warns.len(), 1, "the second identical warn is deduped");
    }
}
