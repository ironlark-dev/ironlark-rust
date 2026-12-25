use core::fmt;

use super::{ErrorKind, code};
#[cfg(doc)]
use super::{Refusal, Result};
use crate::ids::StateId;
use crate::protocol::MachineState;

/// A verb that did not happen.
///
/// Everything a mod asks the world to do can be turned down, so those verbs
/// answer [`Result`] and this is the error position. It carries a triple
/// through untouched. A numeric [`code`](Error::code), a
/// [`message`](Error::message) in the words of whoever refused, and a
/// [`data`](Error::data) blob. Branch on [`kind`](Error::kind), which is the
/// reading of the code. Put the message in the log line, because it is the one
/// part that says which of a kind's several causes happened.
///
/// It belongs to no realm. Both preludes carry it, and a verb under
/// [`server`](crate::server) and one under [`client`](crate::client) answer
/// the same type with the same codes in it.
///
/// # There is no `?` in mod code
///
/// A hook returns nothing. There is nowhere for `?` to throw to, and the crate
/// never asks an author to define what a failed hook means, because the answer
/// is different every time. A colour that would not apply is a shrug. A body
/// that never arrived may end the round. So a mod matches the result where the
/// verb was called, says what happened, and continues or stops. A request
/// handler answers a [`Refusal`], and an `Error` does not turn into one: the
/// handler matches the verb's result and writes the refusal itself.
///
/// # Example
///
/// A mod painting each arriving participant's body.
/// [`on_join`](crate::server::hooks) is the hook of a server half for a new
/// player. [`Player`](crate::server::Player) is the player of that
/// event, [`body`](crate::server::Player::body) asks for the
/// character body that participant controls, and
/// [`set_base_color`](crate::Entity::set_base_color) paints every mesh
/// under it. [`Rgba`](crate::Rgba) is the colour and [`ErrorKind`] is what a
/// refusal turns out to be. The [`hooks!`](crate::server::hooks) line names
/// the hook function that the host starts.
///
/// ```
/// // This line imports `Context`, `Player`, `Rgba` and `ErrorKind`.
/// use ironlark::server::prelude::*;
/// // `log` is the standard log package. Add it as `log = "0.4"` in the `Cargo.toml`
/// // of the mod. This SDK sends its lines to the session log of the host.
///
/// // Four values from 0.0 to 1.0. It is a `const` because the color does not change.
/// const RED: Rgba = Rgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
///
/// ironlark::server::hooks!(on_join);
///
/// // The hook gives no result. Thus the hook examines each `Result` here.
/// async fn on_join(_ctx: Context, player: Player) {
///     let body = match player.body().await {
///         Ok(Some(body)) => body,
///         Ok(None) => {
///             log::info!("{player} has no body to paint at this time");
///             return;
///         }
///         Err(e) => {
///             log::warn!("{player} arrived with nothing to paint: {e}");
///             return;
///         }
///     };
///     if let Err(e) = body.set_base_color(RED).await {
///         match e.kind() {
///             ErrorKind::NotDeclared => {
///                 log::error!("this session carries no material row: {e}");
///             }
///             // For all other `ErrorKind` values, the color is not sufficiently important to stop.
///             _ => log::warn!("{player} keeps the colour they had: {e}"),
///         }
///     }
/// }
/// ```
///
/// The host writes its own line for every refusal it issues, so a mod that
/// drops one is not deleting the only record of it. Dropping one silently is
/// still worse than logging it, because the host's line names the mod and not
/// the place in it.
///
/// # Where one comes from
///
/// The host gives most errors. The SDK gives some errors before it sends
/// data to the host. A message that `prost` cannot write gives
/// [`Other`](ErrorKind::Other) with code zero. A
/// [`Player`](crate::server::Player) kept after its hook ends gives
/// [`Gone`](ErrorKind::Gone), as a player who left the session.
#[derive(Debug, Clone, PartialEq)]
pub struct Error {
    code: u32,
    message: String,
    data: Vec<u8>,
}

impl Error {
    pub(crate) fn new(code: u32, message: String, data: Vec<u8>) -> Self {
        Self {
            code,
            message,
            data,
        }
    }

    /// Reads [`code`](Error::code) as one of the [`ErrorKind`] cases, or
    /// [`Other`](ErrorKind::Other) with the number left intact. This is the
    /// value a mod branches on.
    pub fn kind(&self) -> ErrorKind {
        match self.code {
            code::REFUSAL => ErrorKind::Refused,
            code::TOO_LARGE => ErrorKind::TooLarge,
            code::NOT_DECLARED => ErrorKind::NotDeclared,
            code::OVERLOADED => ErrorKind::Overloaded,
            code::NOT_CARRIED => ErrorKind::NotCarried,
            code::NO_TRANSITION => ErrorKind::NoTransition,
            code::GONE => ErrorKind::Gone,
            code::UNAVAILABLE => ErrorKind::Unavailable,
            code::ALREADY_IN_STATE => ErrorKind::AlreadyInState,
            code::STALE => ErrorKind::Stale,
            code::DECIDED_BY_PLAYER => ErrorKind::DecidedByPlayer,
            _ => ErrorKind::Other,
        }
    }

    /// The number as the host sent it, unmapped. For a log line, and for
    /// telling two [`Other`](ErrorKind::Other) errors apart. Code zero is not
    /// a code of the host.
    pub fn code(&self) -> u32 {
        self.code
    }

    /// The sentence about this refusal, in the words of whoever issued it. It
    /// is the only part that separates the several causes a single
    /// [`ErrorKind`] covers, so it belongs in the log line a mod writes.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The data of the refusal. Only a refusal that names a state has data,
    /// and [`state`](Error::state) reads it. For a different refusal, the data
    /// is empty. Read the [`message`](Error::message).
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// The state this refusal names, in the type `S` the caller holds states
    /// in: the state the body is in for
    /// [`AlreadyInState`](ErrorKind::AlreadyInState), and the state the
    /// machine is in for [`NoTransition`](ErrorKind::NoTransition) and
    /// [`Stale`](ErrorKind::Stale). `None`
    /// for every other kind, and for a state `S` has no variant for.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // `airborne` is a state of the movement machine of a different mod.
    /// // `resolve::state` found it one time.
    /// fn advice(refusal: &Error, airborne: StateId) -> &'static str {
    ///     match refusal.state::<StateId>() {
    ///         Some(state) if state == airborne => "land first",
    ///         Some(_) => "stand still",
    ///         None => "try again",
    ///     }
    /// }
    /// ```
    pub fn state<S: MachineState>(&self) -> Option<S> {
        match self.kind() {
            ErrorKind::AlreadyInState | ErrorKind::NoTransition | ErrorKind::Stale => {}
            _ => return None,
        }
        let bytes: [u8; 4] = self.data.as_slice().try_into().ok()?;
        S::from_state_id(StateId(u32::from_le_bytes(bytes)))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "host refused (code {}): {}", self.code, self.message)
    }
}

impl core::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_code_of_the_contract_reads_as_its_own_kind_and_an_unknown_code_as_other() {
        for (code, kind) in [
            (0, ErrorKind::Other),
            (1, ErrorKind::Refused),
            (2, ErrorKind::TooLarge),
            (3, ErrorKind::NotDeclared),
            (4, ErrorKind::Overloaded),
            (5, ErrorKind::Other),
            (6, ErrorKind::NotCarried),
            (7, ErrorKind::NoTransition),
            (8, ErrorKind::Gone),
            (9, ErrorKind::Unavailable),
            (10, ErrorKind::AlreadyInState),
            (11, ErrorKind::Stale),
            (12, ErrorKind::DecidedByPlayer),
            (100, ErrorKind::Other),
            (9001, ErrorKind::Other),
        ] {
            let error = Error::new(code, String::new(), Vec::new());
            assert_eq!(error.kind(), kind, "code {code}");
        }
    }

    #[test]
    fn a_refusal_names_a_state_only_for_a_state_kind_with_four_bytes_of_data() {
        for (code, data, state) in [
            (
                code::ALREADY_IN_STATE,
                3_u32.to_le_bytes().to_vec(),
                Some(StateId(3)),
            ),
            (
                code::NO_TRANSITION,
                3_u32.to_le_bytes().to_vec(),
                Some(StateId(3)),
            ),
            (code::STALE, 3_u32.to_le_bytes().to_vec(), Some(StateId(3))),
            (code::REFUSAL, 3_u32.to_le_bytes().to_vec(), None),
            (code::NO_TRANSITION, vec![3, 0], None),
        ] {
            let refusal = Error::new(code, String::new(), data);
            assert_eq!(refusal.state::<StateId>(), state, "code {code}");
        }
    }
}
