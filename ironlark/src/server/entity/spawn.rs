//! Spawning an instance of a declared archetype, optionally in the model it is
//! spawned with.

use core::future::IntoFuture;

use super::{Entity, SpawnPoint};
use crate::HostOperation;
use crate::error::Result;
use crate::protocol::{ArchetypeSource, ModelSource, ShowableModel, SpawnableArchetype};

impl Entity {
    /// Spawns an instance of a declared archetype and answers its number.
    ///
    /// This is how content enters a session. A content mod spawns its props in
    /// `init` and keeps their numbers for the rest of the run. A gamemode spawns
    /// a body per arrival, and [`Player::control`](crate::server::Player::control)
    /// then gives the body to the player.
    ///
    /// Server realm, and only that. A client half renders what the session tells
    /// it about and creates nothing of its own.
    ///
    /// The call answers a [`Spawn`], and nothing reaches the host until it is
    /// awaited. Before the await, [`Spawn::model`] names the model the body is
    /// spawned in, which every participant sees from the body's first frame.
    ///
    /// # What the archetype may be
    ///
    /// A declared archetype, and nothing else. This mod's own is the item its
    /// manifest mints. The declaration is a row in `mod.toml`,
    ///
    /// ```toml
    /// [[declares.model]]
    /// id = "door"
    /// file.path = "door.glb"
    ///
    /// [[declares.archetype]]
    /// id = "door"
    /// model = "door"
    /// ```
    ///
    /// and [`declares!`](crate::declares) turns that `id` into
    /// `archetype::Door`, reached in a real crate as
    /// `protocol::archetype::Door`. The item resolves its name once, on its
    /// first spawn, so a misspelling is a compile error rather than a refusal
    /// in a session.
    ///
    /// Another mod's archetype is spelled in full, `author:mod/archetype/door`,
    /// and resolved with
    /// [`resolve::archetype`](crate::server::resolve::archetype), whose
    /// [`ArchetypeId`](crate::ArchetypeId) this verb takes in place of the
    /// item. See [`SpawnableArchetype`].
    ///
    /// # Example
    ///
    /// A door mod hanging its own door, and a gamemode putting an arrival in a
    /// red mannequin, so a plain spawn and a spawn with a model stand next to
    /// each other.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // In your mod, write `ironlark::declares!("../mod.toml")` in a file that the two
    /// // halves include. Its `[[declares.archetype]]` blocks make `archetype::Door` and
    /// // `archetype::Mannequin`. Its `[[declares.model]] id = "mannequin-red"` makes
    /// // `model::MannequinRed`. `Entity`, `Player`, `SpawnPoint` and `Vec3` come from
    /// // the `prelude` on the first line.
    /// async fn hang_a_door() {
    ///     let at = SpawnPoint {
    ///         position: Vec3::new(-4.0, 0.0, 4.0),
    ///         yaw: 0.0,
    ///     };
    ///     // The `id` lets a different mod find the door.
    ///     match Entity::spawn(protocol::archetype::Door, at).id("door/north").await {
    ///         Ok(door) => log::info!("the north door is {door:?}"),
    ///         Err(e) => log::error!("no door this session: {e}"),
    ///     }
    /// }
    ///
    /// async fn dress_the_arrival(player: Player, at: SpawnPoint) {
    ///     let body = match Entity::spawn(protocol::archetype::Mannequin, at)
    ///         .model(protocol::model::MannequinRed)
    ///         .await
    ///     {
    ///         Ok(body) => body,
    ///         Err(e) => {
    ///             log::error!("no body for {player}: {e}");
    ///             return;
    ///         }
    ///     };
    ///     if let Err(e) = player.control(body).await {
    ///         log::error!("the body is nobody's: {e}");
    ///     }
    /// }
    /// ```
    ///
    /// # What refuses
    ///
    /// A refused spawn spawns nothing.
    ///
    /// - An archetype no enabled mod declares, or a model no model block
    ///   declares: [`NotDeclared`](crate::ErrorKind::NotDeclared), at
    ///   the item's first resolve or at the spawn.
    /// - A model the archetype cannot be spawned in:
    ///   [`Refused`](crate::ErrorKind::Refused), naming what to change. The
    ///   archetype's model has no skin, which every shape-only archetype is; the
    ///   model has no skin; or the model maps onto another rig-spec than the
    ///   archetype model, where the sentence names both.
    /// - An `id` that [`set_id`](Entity::set_id) does not accept:
    ///   [`Refused`](crate::ErrorKind::Refused).
    /// - The host failing to answer: [`Other`](crate::ErrorKind::Other) with
    ///   the host's sentence.
    ///
    /// Nothing about the transform can refuse. See [`SpawnPoint`].
    ///
    /// # What you get back
    ///
    /// The new instance's number, minted before the await returns and before any
    /// hook can name it. Keep it anywhere, a [`State`](crate::State) cell or a
    /// map. See [`Entity`].
    ///
    /// The entity is in the world when the `await` gives its number. But the world
    /// loads the scene of an archetype in a subsequent frame. Thus
    /// [`part`](Entity::part) cannot find a part of the scene in the first frames.
    ///
    /// The entity has an `id` only when [`Spawn::id`] or [`set_id`](Entity::set_id)
    /// gives it one. The number of the entity is correct from the first frame, with or
    /// with no `id`.
    pub fn spawn<'a>(
        archetype: impl SpawnableArchetype,
        at: SpawnPoint,
    ) -> Spawn<'a, impl HostOperation<SpawnInput<'a>, Output = Result<Entity>> + Copy> {
        Spawn {
            input: SpawnInput {
                archetype: archetype.source(),
                at,
                model: None,
                id: None,
            },
            operation: spawn_entity,
        }
    }
}

/// A spawn settled into a value: the archetype, where it lands, and the model
/// it is spawned in. [`Entity::spawn`] answers one, and awaiting it spawns the
/// instance and answers its [`Entity`].
///
/// Nothing reaches the host until the await, so a spawn can be built in one
/// place and fired in another. It is `Copy`.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is a part of this mod with `ironlark::declares!("../mod.toml")` in
/// // it. It makes the archetype and model items from the blocks of the manifest.
/// async fn arrive(at: SpawnPoint, on_the_red_team: bool) -> Result<Entity> {
///     let spawn = Entity::spawn(protocol::archetype::Mannequin, at);
///     if on_the_red_team {
///         spawn.model(protocol::model::MannequinRed).await
///     } else {
///         spawn.await
///     }
/// }
/// ```
///
/// `futures::join!` and the like take a future, so pass them
/// `spawn.into_future()`.
///
/// # What refuses
///
/// Awaiting answers what [`Entity::spawn`] lists. Building one refuses nothing.
#[must_use = "a spawn happens when awaited"]
#[derive(Clone, Copy)]
pub struct Spawn<'a, Op> {
    input: SpawnInput<'a>,
    operation: Op,
}

/// The inputs of the host function of [`Spawn`].
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct SpawnInput<'a> {
    archetype: ArchetypeSource,
    at: SpawnPoint,
    model: Option<ModelSource>,
    id: Option<&'a str>,
}

impl<'a, Op> Spawn<'a, Op> {
    /// The model the body is spawned in, its spawn model, in place of the
    /// archetype's own model.
    ///
    /// All players see it from the first frame of the body. It shows below
    /// each model that a mod shows with [`show_model`](Entity::show_model).
    /// No function removes it. When the last shown model goes, with
    /// [`ShownModel::withdraw`](crate::server::ShownModel::withdraw), the body
    /// shows it again.
    ///
    /// It stops when the mod that declares the model goes out of the session.
    /// Then the body shows the model of its archetype. The body keeps the walk
    /// of the archetype model.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes the two items from the blocks of the example manifest.
    /// async fn red_body(at: SpawnPoint) -> Result<Entity> {
    ///     Entity::spawn(protocol::archetype::Mannequin, at)
    ///         .model(protocol::model::MannequinRed)
    ///         .await
    /// }
    /// ```
    ///
    /// The model must fit the archetype's: what refuses is listed on
    /// [`Entity::spawn`], and a refused model spawns nothing.
    pub fn model(mut self, model: impl ShowableModel) -> Self {
        self.input.model = Some(model.source());
        self
    }

    /// The `id` of the entity of the spawn, from its first tick.
    ///
    /// The same as [`Entity::set_id`] after the spawn, but the entity has the `id`
    /// before a hook or a different mod can see the entity. The full `id` has the name
    /// of this mod, the owner of the entity.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // `declares!` makes `archetype::Door` from a block of the example manifest. A
    /// // different mod finds the door as "<this mod>/entity/door/north".
    /// async fn hang_the_north_door(at: SpawnPoint) -> Result<Entity> {
    ///     Entity::spawn(protocol::archetype::Door, at)
    ///         .id("door/north")
    ///         .await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The `await` gives [`Refused`](crate::ErrorKind::Refused) and adds no entity when
    /// [`Entity::set_id`] does not accept the `id`.
    pub fn id(mut self, id: &'a str) -> Self {
        self.input.id = Some(id);
        self
    }
}

impl<'a, Op: HostOperation<SpawnInput<'a>>> IntoFuture for Spawn<'a, Op> {
    type Output = Op::Output;
    type IntoFuture = Op::Future;

    fn into_future(self) -> Op::Future {
        self.operation.start(self.input)
    }
}

async fn spawn_entity(input: SpawnInput<'_>) -> Result<Entity> {
    let archetype = input.archetype.id()?;
    let model = match input.model {
        Some(model) => Some(model.id()?),
        None => None,
    };
    crate::host::entity::spawn(archetype, model, input.id, input.at).await
}
