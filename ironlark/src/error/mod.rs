//! The two error types. A host verb gives an [`Error`]. A function of the
//! author that gives the reply to a request gives a [`Refusal`].

/// The codes that this SDK reads, with the numbers of the host. The SDK gives
/// a code that is not in this list as [`ErrorKind::Other`].
pub(crate) mod code;
mod kind;
mod refusal;
mod verb_error;

pub use kind::ErrorKind;
pub use refusal::Refusal;
pub use verb_error::Error;

/// The crate's result, with [`Error`] in the error position.
///
/// Each host verb gives this result. A function that you give to
/// [`respond`](crate::protocol::RequestSpec::respond) gives
/// `Result<Resp, Refusal>`, because its error is a reply to a different mod.
/// Refer to [`Refusal`].
///
/// ```
/// // This line imports `Result`, `Entity`, `SpawnPoint` and `Vec3`.
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
///
/// // The second type of `Result` is `Error` if you do not write it. Thus you write
/// // the result of a function with one type. A function of the author can write a
/// // different error type. `declares!` makes `archetype::Door` from the
/// // `[[declares.archetype]]` block of this mod.
/// async fn hang_a_door() -> Result<Entity> {
///     let at = SpawnPoint { position: Vec3::new(0.0, 0.0, 4.0), yaw: 0.0 };
///     Entity::spawn(protocol::archetype::Door, at).await
/// }
/// ```
pub type Result<T, E = Error> = core::result::Result<T, E>;
