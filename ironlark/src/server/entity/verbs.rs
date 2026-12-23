use super::Entity;
use crate::error::Result;

/// The world verbs, each documented once and answering the same way on both
/// build targets.
impl Entity {
    /// Removes the entity and everything beneath it from the world.
    ///
    /// The whole instance goes, children included, so a scene-backed archetype
    /// leaves nothing of its tree behind. Every id this mod or any other gave
    /// it goes with it. Thus a subsequent
    /// [`world::entity_by_id`](crate::server::world::entity_by_id) gives `None`.
    ///
    /// # Only the mod that spawned it
    ///
    /// Deliberately narrower than every other verb here. A mod that declares the
    /// archetype may drive an instance and write its rows, because it ships the
    /// behaviour. It may not destroy one, because the instance exists on some
    /// other mod's account and that mod's bookkeeping is what a despawn
    /// invalidates. Handling a participant's event does not reach here either.
    /// An event lets a mod affect a player, never end that player's body.
    ///
    /// Two things cross from outside. An operator's `[grants]` row naming
    /// `remove` over the entity's owner, and the gamemode role, which carries a
    /// remove grant over every owner for the session. Clearing the field between
    /// rounds is the session's own business. Neither reaches a player's body,
    /// however wide the row is written, and that is settled before any grant is
    /// consulted. The spawner still reaches its own, so a gamemode that spawned
    /// a body may remove it.
    ///
    /// # What refuses
    ///
    /// An entity that has already left answers [`Gone`](crate::ErrorKind::Gone).
    /// A removal the reach above does not admit reads as
    /// [`Refused`](crate::ErrorKind::Refused).
    ///
    /// The rest read as [`Other`](crate::ErrorKind::Other) with the host's
    /// sentence, so log the message rather than the kind.
    ///
    /// Once the removal lands, every copy of the number answers
    /// [`Gone`](crate::ErrorKind::Gone). A refused removal leaves the entity and
    /// its number as they were.
    pub async fn despawn(self) -> Result<()> {
        crate::host::entity::despawn(self).await
    }

    /// Resolves a named descendant of any entity to an entity of its own.
    ///
    /// The path is the names the artist gave the nodes, `"a/b"` stepping down.
    /// An empty path is this entity. Unnamed nodes are transparent, so the path
    /// follows what is named rather than the file's shape, and a model
    /// re-exported with different wrapper nodes still resolves the same way.
    ///
    /// It exists because a row usually belongs to one piece of a model rather
    /// than the whole of it. A mod recolouring a door reaches the `panel` node
    /// through here first and paints that, so the write lands on the panel
    /// rather than on the frame and the hinges as well. See
    /// [`set_base_color`](Entity::set_base_color), which paints a whole subtree.
    ///
    /// # What refuses
    ///
    /// An entity that has left answers [`Gone`](crate::ErrorKind::Gone). A path
    /// no named descendant answers to reads as
    /// [`Other`](crate::ErrorKind::Other).
    ///
    /// A scene loads asynchronously, so a part is absent for the first frames of
    /// an entity's life and the call refuses until it arrives. That is not an
    /// error state to give up on. Log it and let the next tick or the next press
    /// try again. It is also why resolving parts in `init`, right after the
    /// spawn, does not work.
    ///
    /// # What you get back
    ///
    /// The part's number, the same for that body and path for as long as the
    /// body lives, whichever model it shows. Keep it rather than asking again.
    /// While the model the body shows lacks the path, a call naming the part
    /// answers [`Unavailable`](crate::ErrorKind::Unavailable), and a write made
    /// then shows once a model with the path is shown. No reach check runs here.
    /// What a mod may do to a part is decided at the write.
    pub async fn part(self, path: &str) -> Result<Entity> {
        crate::host::entity::part(self, path).await
    }
}
