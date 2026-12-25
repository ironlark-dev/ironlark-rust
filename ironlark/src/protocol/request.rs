//! The declaration of a request, and the send that reads it.

use crate::context::Context;
use crate::error::{Refusal, Result};
use crate::protocol::{decode, encode, resolved};
use crate::server::player::Player;
use core::future::Future;
use prost::Message;

/// A declared request: the client half asks, the server half answers, and the
/// answer may be no.
///
/// [`declares!`](crate::declares) writes this impl on the request's own
/// payload type, from an `rpc` inside a `service` block in the mod's
/// `protocol.proto`. The service's name says which half answers, and
/// `service Client` is refused where it is written: that direction is not
/// served, and the schema is where an author is told so.
///
/// One name, two types. The type carrying this impl is what the caller hands
/// over, and [`Response`](Self::Response) is what comes back. The response may
/// be any message the schema defines, a type that declares a signal of its own
/// included — reusing one rather than minting a near-copy is the intended
/// thing, and the `Response` suffix is a guideline for when a fresh type is
/// right.
///
/// It is the one awaited act in the SDK, and the one place a
/// [`Result`](crate::Result) is an ANSWER somebody waited for rather than a
/// report. [`SendRequest::send`](crate::client::SendRequest::send) sends it from
/// the client half, and [`respond`](Self::respond) gives the reply. That
/// handler returns `Result<Response, Refusal>`, and both arms ride the same
/// wire back, so a [`Refusal`](crate::Refusal) reaches the caller as an
/// [`Error`](crate::Error) of kind [`Refused`](crate::ErrorKind::Refused)
/// carrying the handler's own words.
///
/// A request is offered to the mod that declared it and to no other, so two
/// authors may both ship an `open` without either answering for the other.
///
/// ```
/// use ironlark::protocol::RequestSpec;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // The line that the page does not show is
/// // `mod protocol { ironlark::declares!(); }` for the schema of this example:
/// //
/// // `service Server { rpc Open(OpenRequest) returns (Latch); }`
/// // `message OpenRequest { uint32 force = 1; }`
/// //
/// // The result is `protocol::OpenRequest`, with the `impl` below. Here `Latch` is
/// // the reply. It also declares a signal in the same schema.
/// assert_eq!(<protocol::OpenRequest as RequestSpec>::NAME, "open");
///
/// // The reply type also comes from the schema. You can read it as the `Response` type of the trait.
/// fn answers_a_latch<R: RequestSpec<Response = protocol::Latch>>() {}
/// answers_a_latch::<protocol::OpenRequest>();
/// ```
///
/// # Errors
///
/// The first use of the type gives [`NotDeclared`](crate::ErrorKind::NotDeclared) when no
/// enabled mod declares [`NAME`](Self::NAME). [`respond`](Self::respond) can give that error
/// to no function, thus it writes the error in the log. The page of
/// [`SendRequest`](crate::client::SendRequest) gives each error that the mod that sends the
/// request can get.
pub trait RequestSpec: Message + Default {
    /// What the answer carries.
    type Response: Message + Default;

    /// The declared name: the `rpc`'s name in the manifest charset, so
    /// `rpc Open` declares `open`.
    const NAME: &'static str;

    /// Answers this request: the handler runs whenever a client half asks the
    /// name this type declares.
    ///
    /// The registration opens with the request type, so the line names the
    /// question and nothing else has to. `handler` is given the event, the
    /// [`Player`](crate::server::Player) whose client half asked, and the
    /// request already decoded into `Self`. It answers
    /// [`Response`](Self::Response) or a [`Refusal`](crate::Refusal), and both
    /// arms ride the same wire back, so a no reaches the caller as an
    /// [`Error`](crate::Error) of kind [`Refused`](crate::ErrorKind::Refused)
    /// carrying the handler's own words rather than as silence.
    ///
    /// This is the one handler in a server half with a caller waiting on it,
    /// and therefore the one place a [`Result`](crate::Result) is an ANSWER
    /// rather than a report. A closure needs no type annotations, because
    /// `Self` settles the third argument and [`Response`](Self::Response) the
    /// success arm:
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // In your mod, write `mod protocol { ironlark::declares!(); }` here. The line
    /// // that the page does not show is the result of these lines
    /// //
    /// // `service Server { rpc Open(OpenRequest) returns (Latch); }`
    /// // `message OpenRequest { uint32 force = 1; }`
    /// //
    /// // in the `protocol.proto` file of the mod. `Context`, `Player`,
    /// // `Refusal`, `Result` and `RequestSpec` come from the `prelude`.
    /// use protocol::{Latch, OpenRequest};
    ///
    /// ironlark::server::hooks!(init);
    ///
    /// async fn init() {
    ///     // A function with a name. All halves, small or large, can use this form.
    ///     OpenRequest::respond(open);
    /// }
    ///
    /// async fn open(_ctx: Context, _caller: Player, ask: OpenRequest) -> Result<Latch, Refusal> {
    ///     if ask.force > 10 {
    ///         return Err(Refusal::out_of_range("force", 0..=10));
    ///     }
    ///     Ok(Latch { open: true })
    /// }
    ///
    /// // The same function, written in the line with `|_context, _caller, ask|`. `ask` is an `OpenRequest`, and the reply is a
    /// // `Latch`, because `OpenRequest::respond` tells the types.
    /// OpenRequest::respond(|_context, _caller, ask| async move {
    ///     Ok(Latch { open: ask.force > 0 })
    /// });
    /// ```
    ///
    /// A request is offered to the mod that declared it and to no other, so
    /// answering says nothing about anybody else's `open`.
    ///
    /// # When to register, and what a second one does
    ///
    /// [`init`](crate::server::hooks) is the usual place, and it is
    /// not the only legal one: a handler may be registered at any moment the
    /// half is running. A name asked before anything answers it refuses the
    /// caller, which is the same answer a session gives for a half that never
    /// registered at all.
    ///
    /// Registering the same request again REPLACES the handler and writes a
    /// `debug` line saying so, for the reason
    /// [`SignalSpec::observe`](super::SignalSpec::observe) gives.
    ///
    /// # What refuses
    ///
    /// Nothing here, because registering answers no [`Result`](crate::Result).
    /// A name no enabled mod declares is an `error` line naming the request,
    /// written at this call; the handler is not installed and the request goes
    /// on being refused.
    ///
    /// The handler itself refuses in two ways. A payload that will not decode
    /// as `Self` is turned into a refusal before the handler is entered, so a
    /// handler never sees a half-parsed value. Everything after that is the
    /// handler's own no, written as a [`Refusal`](crate::Refusal) case naming
    /// the rule the caller broke.
    fn respond<F, Fut>(handler: F)
    where
        F: Fn(Context, Player, Self) -> Fut + 'static,
        Fut: Future<Output = Result<Self::Response, Refusal>> + 'static,
    {
        crate::host::dispatch::respond::<Self, F, Fut>(handler);
    }
}

pub(crate) async fn request<R: RequestSpec>(request: &R) -> Result<R::Response> {
    let id = resolved::request(R::NAME)?;
    let bytes = encode(request);
    let answer = crate::host::request::request::<R>(id, bytes).await?;
    decode(&answer)
}
