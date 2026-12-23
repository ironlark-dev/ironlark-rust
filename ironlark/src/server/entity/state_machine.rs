//! Moving a state machine an entity carries into a state, and reading the state it is in.

use super::Entity;
use crate::error::{Error, Result};
use crate::ids::{StateId, StateMachineId};
use crate::protocol::{MachineState, StateMachine};

impl Entity {
    /// Moves the state machine `state` belongs to into `state`, for every
    /// participant, when this entity carries the machine and the machine's
    /// `transitions` allow the move. Answers the state the machine left, in the
    /// type `state` was given in. A machine already in `state` stays there and
    /// answers `state` itself, so a mod tells a move from no move without
    /// reading first.
    ///
    /// `state` is a variant of the enum `declares!` mints from the mod's own
    /// `[[declares.state-machine]]` block, or a [`StateId`] from
    /// [`resolve::state`](crate::server::resolve::state) for another mod's
    /// machine. [`MachineState`] is the trait both are. The listing writes
    /// out what `declares!` mints for the block, so the page compiles without
    /// the manifest. A mod writes `ironlark::declares!()` for its own `mod.toml`
    /// instead.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol {
    /// #     pub mod state_machine {
    /// #         ironlark::__declared_state_machine!(
    /// #             Lid,
    /// #             "lid",
    /// #             [Closed = "closed", Opening = "opening", Open = "open", Closing = "closing"]
    /// #         );
    /// #     }
    /// # }
    /// // `protocol` is `ironlark::declares!("../mod.toml")` for a manifest that
    /// // declares the machine `lid` with the states `closed`, `opening`, `open` and
    /// // `closing`. It makes `state_machine::Lid`. `Context`, `Player`,
    /// // `Entity` and `Vec3` come from the `prelude`.
    /// use protocol::state_machine::Lid;
    ///
    /// ironlark::server::hooks!(on_interact);
    ///
    /// async fn on_interact(
    ///     _ctx: Context,
    ///     _player: Player,
    ///     target: Entity,
    ///     _hit_point: Vec3,
    ///     _distance: f32,
    /// ) {
    ///     let lid = match target.current_state::<Lid>().await {
    ///         Ok(Some(lid)) => lid,
    ///         Ok(None) => {
    ///             log::warn!("the entity used carries no lid");
    ///             return;
    ///         }
    ///         Err(e) => {
    ///             log::warn!("the lid could not be read: {e}");
    ///             return;
    ///         }
    ///     };
    ///     // From `Closed` or `Closing`, go to `Opening`. From `Open` or `Opening`, go to `Closing`.
    ///     let asked = match lid {
    ///         Lid::Closed | Lid::Closing => Lid::Opening,
    ///         Lid::Open | Lid::Opening => Lid::Closing,
    ///     };
    ///     match target.enter_state(asked).await {
    ///         Ok(_) => {}
    ///         Err(refusal) => log::warn!("the lid did not move: {refusal}"),
    ///     }
    /// }
    /// ```
    ///
    /// # What refuses
    ///
    /// [`NotCarried`](crate::ErrorKind::NotCarried) for an entity that does not
    /// carry the machine. [`NoTransition`](crate::ErrorKind::NoTransition) for
    /// a move the machine's `transitions` do not allow from the state it is in.
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a machine or a
    /// state no enabled mod declares. [`Refused`](crate::ErrorKind::Refused)
    /// with the host's sentence when this mod does not reach the entity, which
    /// is the reach rule [`set_component`](Entity::set_component) states.
    /// [`Other`](crate::ErrorKind::Other) after a move whose left state the
    /// type has no variant for: the machine did move, and the error names the
    /// number the host answered.
    pub async fn enter_state<S: MachineState>(self, state: S) -> Result<S> {
        let id = state.source().id()?;
        let left = crate::host::entity::enter_state(self, id).await?;
        S::from_state_id(left).ok_or_else(|| {
            Error::new(
                0,
                format!(
                    "the machine moved, but the host answered state {left} as the one it left, \
                     which this type has no variant for"
                ),
                Vec::new(),
            )
        })
    }

    /// The state this entity's machine `M` is in, as a variant of `M`, or
    /// `None` when this entity does not carry the machine, or carries it inside
    /// a state its parent machine is not in. Any mod may ask about any entity.
    ///
    /// `M` is the enum `declares!` mints from the mod's own
    /// `[[declares.state-machine]]` block, and [`StateMachine`] is what that
    /// enum is. A machine another mod declares is read with
    /// [`current_state_of`](Entity::current_state_of) instead.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol {
    /// #     pub mod state_machine {
    /// #         ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
    /// #     }
    /// # }
    /// // `declares!("../mod.toml")` makes `protocol::state_machine::Lid` from the block
    /// // `[[declares.state-machine]]` of this mod, with `id = "lid"` and
    /// // `states = ["closed", "open"]`.
    /// use protocol::state_machine::Lid;
    ///
    /// async fn report(chest: &Entity) {
    ///     match chest.current_state::<Lid>().await {
    ///         Ok(Some(Lid::Open)) => log::info!("the chest stands open"),
    ///         Ok(Some(Lid::Closed)) => log::info!("the chest is shut"),
    ///         Ok(None) => log::info!("this entity has no lid"),
    ///         Err(e) => log::warn!("the lid could not be read: {e}"),
    ///     }
    /// }
    /// ```
    ///
    /// # What refuses
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a machine no
    /// enabled mod declares. [`Other`](crate::ErrorKind::Other) with the host's
    /// sentence for an entity that no longer exists, and for a state the enum
    /// has no variant for, naming the number the host answered.
    pub async fn current_state<M: StateMachine>(self) -> Result<Option<M>> {
        let machine = M::resolved()?;
        let Some(state) = crate::host::entity::current_state(self, machine).await? else {
            return Ok(None);
        };
        match M::from_state_id(state) {
            Some(variant) => Ok(Some(variant)),
            None => Err(Error::new(
                0,
                format!("the host answered state {state}, which this enum has no variant for"),
                Vec::new(),
            )),
        }
    }

    /// The state this entity's machine `machine` is in, or `None` when this
    /// entity does not carry the machine, or carries it inside a state its
    /// parent machine is not in. Any mod may ask about any entity.
    ///
    /// The machine is a [`StateMachineId`] from
    /// [`resolve::state_machine`](crate::server::resolve::state_machine), which
    /// is how a mod reads a machine another mod declares. A mod's own machine
    /// is read with [`current_state`](Entity::current_state), which answers its
    /// enum.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // The machine of a different mod and its state `open`. The mod finds them by name one time.
    /// #[derive(Clone, Copy)]
    /// struct Lid {
    ///     machine: StateMachineId,
    ///     open: StateId,
    /// }
    ///
    /// ironlark::state! {
    ///     static LID: Option<Lid> = None;
    /// }
    ///
    /// async fn is_open(chest: &Entity) -> Result<bool> {
    ///     let lid = match LID.get() {
    ///         Some(lid) => lid,
    ///         None => {
    ///             let machine = resolve::state_machine("author:mod/state-machine/lid")?;
    ///             let open = resolve::state(machine, "open")?;
    ///             let lid = Lid { machine, open };
    ///             LID.set(Some(lid));
    ///             lid
    ///         }
    ///     };
    ///     let current = chest.current_state_of(lid.machine).await?;
    ///     Ok(current == Some(lid.open))
    /// }
    /// ```
    ///
    /// # What refuses
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a machine id
    /// this session never gave. [`Other`](crate::ErrorKind::Other) with the
    /// host's sentence for an entity that no longer exists.
    pub async fn current_state_of(self, machine: StateMachineId) -> Result<Option<StateId>> {
        crate::host::entity::current_state(self, machine).await
    }
}
