/// A thing in the world, a prop, a vehicle or a player's body, as one number.
///
/// The session mints the number at the spawn. It is the same on the server and
/// on every machine in the session, it is never 0, and it is never handed out
/// twice. Holding one grants nothing. Every verb checks at the call whether this
/// mod may do that act to that thing, and reading needs no reach at all.
///
/// The two halves of a mod can hold one. The client half can use the reads [`Entity::get_component`],
/// [`Entity::field`] and [`Entity::state_row`]. All other verbs are for the server half only.
///
/// # Keeping one
///
/// A mod keeps an entity anywhere it keeps a value. It is `Copy`, a key in a
/// `HashMap` or a `BTreeMap`, a value in a [`State`](crate::State) cell, and a
/// field of a message, where the schema types the field `ironlark.Entity`.
/// [`Entity::spawn`], [`Entity::part`],
/// [`world::entity_by_id`](crate::server::world::entity_by_id),
/// [`world::find_entities`](crate::server::world::find_entities),
/// [`Player::body`](crate::server::Player::body), a ray hit and
/// the hooks all hand one over.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
///
/// // `door` is an archetype of this mod. Its `mod.toml` declares it adjacent to the
/// // model that it shows:
/// //
/// // `[[declares.model]]`
/// // `id = "door"`
/// // `file.path = "door.glb"`
/// //
/// // `[[declares.archetype]]`
/// // `id = "door"`
/// // `model = "door"`
/// //
/// // `ironlark::declares!("../mod.toml")` makes `archetype::Door` from that block.
/// // `Entity`, `SpawnPoint` and `Vec3` come from the `prelude` above.
/// ironlark::state! {
///     static DOOR: Option<Entity> = None;
/// }
///
/// async fn remember_the_door() {
///     let at = SpawnPoint { position: Vec3::new(0.0, 0.0, 0.0), yaw: 0.0 };
///     let Ok(door) = Entity::spawn(protocol::archetype::Door, at).await else {
///         log::error!("the door did not spawn");
///         return;
///     };
///     DOOR.set(Some(door));
///     if let Err(e) = door.set_label("push").await {
///         log::warn!("the door carries no label: {e}");
///     }
/// }
/// ```
///
/// Forgetting a number does nothing to the thing it names. Removing the thing
/// is [`Entity::despawn`], and every copy of the number answers
/// [`Gone`](crate::ErrorKind::Gone) after it.
///
/// # Present, or gone
///
/// A number names a present thing until it leaves the world, and nothing for the
/// rest of the session. A call on it answers [`Gone`](crate::ErrorKind::Gone)
/// once the thing has left, for good, and
/// [`Unavailable`](crate::ErrorKind::Unavailable) while it is not here now and
/// may come back, as a [`part`](Entity::part) is while the shown model lacks
/// its path. A number the session never minted answers
/// [`Refused`](crate::ErrorKind::Refused).
///
/// It is not a save key, because each session counts from the start again. Nor
/// is it the mod's own id, which [`Entity::set_id`] gives and [`Entity::id`]
/// reads.
///
/// `Entity::default()` is entity 0, which no entity has, so every call on it
/// answers [`Gone`](crate::ErrorKind::Gone); a message field never written reads as it.
///
/// # A number is not reach
///
/// [`Player::body`](crate::server::Player::body) gives a body that keeps its
/// number after the hook stops. What a mod may do to it is
/// asked at each write. A mod that did not spawn a player's body reaches it
/// shortly after that player acted on the mod: pressed a key bound to one of
/// its hooks, whose client half then sent it a request, used one of its
/// entities, or touched one of its colliders. A join, a leave, a tick and a
/// signal are nobody's act. So a mod that moves, from its tick, a body it did
/// not spawn and that no recent act of its player reached meets a refusal.
///
/// Two callers are admitted anyway, on grounds that have nothing to do with the
/// event. A mod moves a body it spawned itself, as its spawner, which
/// is how a gamemode publishes where everybody is from its own tick. And a mod
/// whose manifest names a decoration row in `[mod] body-permissions` may write
/// THAT row on any controlled body at any time, which is how one mod puts a line
/// of text over every player. See [`Entity::set_component`], which is
/// where the whole reach rule is written down.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Entity {
    number: u64,
}

impl Entity {
    /// The entity the session minted as `number`, for a test or a fixture.
    pub const fn new(number: u64) -> Self {
        Self { number }
    }
}

/// The number itself, for a log or a test. A message carries the entity itself:
/// its schema types the field `ironlark.Entity`.
impl From<Entity> for u64 {
    fn from(entity: Entity) -> Self {
        entity.number
    }
}

impl core::fmt::Display for Entity {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "entity {}", self.number)
    }
}

impl core::fmt::Debug for Entity {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Entity({})", self.number)
    }
}
