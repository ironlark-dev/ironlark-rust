//! The account of a player.

use crate::ids::UserId;

/// The account of a player in the session.
///
/// The field `user` of a `Player` is `None` for a player with no account. The
/// account does not change while the player is in the session. The two halves
/// use the same `User`.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // `Player` and `UserId` come from the `prelude` import above.
/// fn account_of(player: &Player) -> Option<UserId> {
///     player.user.as_ref().map(|user| user.id)
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct User {
    /// The number of the account. It is the same in each session.
    pub id: UserId,
}
