//! The states of a machine on entities, read with what the ground step measured of each and moved
//! many in one call, from either realm.
//!
//! In each realm, [`world::entities_in_states`](crate::server::world::entities_in_states)
//! reads every entity in some states of a machine, and [`Entity::state_row`] reads one
//! entity. In the server realm,
//! [`world::enter_state_of_each`](crate::server::world::enter_state_of_each) moves them.
//! The client realm moves the states that the step of its player's body
//! reads, which that client decides. Both preludes bring these names.
//!
//! ```
//! use ironlark::client::prelude::*;
//! # mod protocol {
//! #     pub mod state_machine {
//! #         ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
//! #     }
//! # }
//! use protocol::state_machine::Lid;
//!
//! // Opens the `Lid` of the body of this player if it is closed, before the next input.
//! async fn open_own_lid() {
//!     let Some(me) = session::local_player() else {
//!         return;
//!     };
//!     let Ok(Some(body)) = me.body().await else {
//!         return;
//!     };
//!     let Ok(Some(row)) = body.state_row::<Lid>().await else {
//!         return;
//!     };
//!     if row.state == Lid::Closed {
//!         let open = StateMove { entity: body, to: Lid::Open, from: Lid::Closed };
//!         if let Err(e) = world::enter_state_of_each([open]).await {
//!             log::warn!("the lid stayed shut: {e}");
//!         }
//!     }
//! }
//! ```

use crate::Entity;
use crate::declared_component::{ComponentFields, DeclaredField};
#[cfg(doc)]
use crate::ids::StateId;
use crate::ids::Tick;

pub(crate) mod host_rows;
mod reads;
pub(crate) mod verbs;

pub(crate) use host_rows::{AskedFields, RowsPart};
pub use reads::{InStatesRead, StateRowRead};

/// Tells if the last ground step of a body wanted it to travel. The player
/// held a direction, or the mod that moves the body gave it a position.
///
/// The step records it, and each [`StateRow`] of [`world::entities_in_states`](crate::server::world::entities_in_states) gives
/// it. It is not a decision: when the world pushes a body and no direction is
/// given, the value is `NotAsked`. A mod reads it to stop a state when its
/// player wants to move, thus the player does not wait. The two halves can
/// read it. An item that no ground step moves has `NotAsked`.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // If the player of a body tells it to move, the mod releases the body immediately.
/// fn wants_to_go(row: &StateRow<StateId>) -> bool {
///     row.travel == Travel::Asked
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Travel {
    /// The step wanted to move the body to a different position.
    Asked,
    /// The step did not want to move the body.
    NotAsked,
}

/// The last time when a body touched the ground, as the ground step measured
/// it: the fall height, the speed, and the tick.
///
/// The fall height starts at the point where the body went off the ground,
/// not at the top of its jump. Thus a jump on flat ground gives a fall height
/// of approximately 0. A walk off a high edge of 3 m gives approximately 3 m,
/// less the distance that the body went down at the edge. The value is not a
/// decision: the mod that reads it compares it with a limit of the mod.
///
/// [`StateRow::landing`] keeps it until the body touches the ground again, and
/// its `tick` tells if it is new. The two halves can read it.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // A `landing` after the body went into its state, from a height that is more than this mod accepts.
/// fn landed_hard_since(row: &StateRow<StateId>) -> bool {
///     row.landing
///         .is_some_and(|landing| landing.tick > row.entered_tick && landing.drop > 1.5)
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    /// The distance in `m` below the point where the body went off the ground,
    /// along the up direction of the ground step. A jump on flat ground gives
    /// approximately 0.
    pub drop: f32,
    /// Metres a second downward as the step it touched on began.
    pub speed: f32,
    /// The tick of the step it touched on.
    pub tick: Tick,
}

/// Whether a body is on the ground or off it as the ground step that last
/// moved it ended, and how far below the point where it left the ground it is
/// while off it.
///
/// The distance is counted along the ground step's up, never below 0: a body
/// rising from a jump is off the ground and 0 below. A body spawned or put
/// somewhere from outside the step leaves the ground at the place it was put,
/// so a body put just above a floor from a high place is about 0 below, not
/// the height it came from. Both realms, as the reads are.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The body is lower than the point where it went off the ground, by more than this mod accepts.
/// fn dropping(row: &StateRow<StateId>) -> bool {
///     matches!(row.ground, Ground::Off { below_takeoff } if below_takeoff > 1.5)
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ground {
    /// No ground step moves it, or no ground step moved it after its spawn or
    /// after a mod put it in a different position.
    Unmeasured,
    /// On the ground.
    On,
    /// Off the ground.
    Off {
        /// Metres below the point where it left the ground, along the ground
        /// step's up, never below 0.
        below_takeoff: f32,
    },
}

/// One entity found by [`world::entities_in_states`](crate::server::world::entities_in_states): which state of the machine it
/// is in, since which tick, and what the ground step measured of it on its
/// last step.
///
/// The measurements are facts in the step's own frame, with no bound chosen by
/// anyone: speeds along the step's up and along the ground, whether travel was
/// asked, whether it is on the ground or off it and how far below the point of
/// leaving it while off, and its last touch-down. A mod judges its own states
/// from them, and compares a landing's tick with `entered_tick` to know whether
/// it landed since it entered its state, so it keeps nothing between its runs.
/// A thing no ground step moves, a chest or a door, answers 0,
/// [`Travel::NotAsked`], [`Ground::Unmeasured`] and no landing, so its state
/// and its time there are the facts it carries. In both realms,
/// [`world::entities_in_states`](crate::server::world::entities_in_states) reads many
/// and [`Entity::state_row`] reads one.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol {
/// #     pub mod state_machine {
/// #         ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
/// #     }
/// # }
/// use protocol::state_machine::Lid;
///
/// // The entities that stayed in `Lid::Open` for more than 60 seconds.
/// fn open_too_long(rows: &[StateRow<Lid>]) -> Vec<Entity> {
///     rows.iter()
///         .filter(|row| row.state == Lid::Open && row.seconds_in_state > 60.0)
///         .map(|row| row.entity)
///         .collect()
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateRow<S, F = ()> {
    /// The entity found.
    pub entity: Entity,
    /// The state it is in, one of those asked.
    pub state: S,
    /// The tick it entered `state`.
    pub entered_tick: Tick,
    /// How long it has been in `state`.
    pub seconds_in_state: f32,
    /// Metres a second along the ground step's up; negative while it moves down.
    pub vertical_speed: f32,
    /// Metres a second along the ground.
    pub horizontal_speed: f32,
    /// Tells if the last ground step of the body wanted it to travel.
    pub travel: Travel,
    /// Whether it is on the ground or off it, and how far below where it left
    /// the ground while off it.
    pub ground: Ground,
    /// Its last touch-down, kept until the next one replaces it; none before
    /// its first.
    pub landing: Option<Landing>,
    /// The fields of the component that [`InStatesRead::with`] or
    /// [`StateRowRead::with`] names, `()` for a read with no component.
    /// [`StateRow::field`] reads one of them.
    pub fields: F,
}

impl<S, F: ComponentFields> StateRow<S, F> {
    /// One field of the component the read gets, with its type.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// use protocol::fall;
    ///
    /// // A `landing` from a height that is more than the drop height of the body.
    /// fn landed_hard(row: &StateRow<StateId, fall::Fields>) -> bool {
    ///     row.landing.is_some_and(|landing| landing.drop > row.field(fall::DropHeight))
    /// }
    /// ```
    pub fn field<V>(&self, field: DeclaredField<F, V>) -> V {
        field.read(&self.fields)
    }
}

/// What [`world::entities_in_states`](crate::server::world::entities_in_states) found: a row per entity, lowest entity number
/// first, and the ticks it was read on.
///
/// The host answers at most 256 rows a call, and the SDK asks again for the
/// rest by itself, so a read of more than 256 may span ticks: `first_tick` and
/// `last_tick` say which, and they are equal for 256 rows or fewer. A mod that
/// needs one tick for many things reads at most that many. Both realms.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol {
/// #     pub mod state_machine {
/// #         ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
/// #     }
/// # }
/// use protocol::state_machine::Lid;
///
/// async fn open_count() -> Result<usize> {
///     let open = world::entities_in_states([Lid::Open]).await?;
///     if open.first_tick != open.last_tick {
///         log::info!("{} lids read over ticks {} to {}", open.rows.len(), open.first_tick, open.last_tick);
///     }
///     Ok(open.rows.len())
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct InStates<S, F = ()> {
    /// One row per entity found.
    pub rows: Vec<StateRow<S, F>>,
    /// The tick the first part was read on.
    pub first_tick: Tick,
    /// The tick the last part was read on; equal to `first_tick` for 256 rows or fewer.
    pub last_tick: Tick,
}

/// One move of [`world::enter_state_of_each`](crate::server::world::enter_state_of_each): the machine `to` belongs to,
/// on `entity`, enters `to`, but only while it is still in `from`, the state
/// the move was decided on.
///
/// `from` is what makes a move decided on a read safe to send later: if
/// anything moved the machine between the read and the move, the move is not
/// made and answers [`Stale`](crate::ErrorKind::Stale), so a mod never undoes
/// a move it did not see. `to` and `from` are states of one machine, of the
/// mod's own enum or [`StateId`]s of another mod's machine. Both realms, as
/// [`world::enter_state_of_each`](crate::server::world::enter_state_of_each) says.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol {
/// #     pub mod state_machine {
/// #         ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
/// #     }
/// # }
/// use protocol::state_machine::Lid;
///
/// // Closes a `Lid` that the mod read as open. If it closed after the read, this has no effect.
/// fn shut(chest: Entity) -> StateMove<Lid> {
///     StateMove { entity: chest, to: Lid::Closed, from: Lid::Open }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateMove<S> {
    /// The entity whose machine moves.
    pub entity: Entity,
    /// The state to enter.
    pub to: S,
    /// The state the move was decided on.
    pub from: S,
}
