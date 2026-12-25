use super::host_rows::{AskedFields, not_a_variant};
use super::reads::{InStatesReadInput, StateRowReadInput};
use super::{InStates, InStatesRead, StateMove, StateRow, StateRowRead};
use crate::Entity;
use crate::HostOperation;
use crate::declared_component::ComponentFields;
use crate::error::{Error, Result};
use crate::ids::{StateId, StateMachineId};
use crate::protocol::{MachineState, StateMachine};

/// The most items one call to the host carries; a longer list goes as several calls.
const ITEMS_PER_CALL: usize = 256;

impl Entity {
    /// This entity's row for the machine `M`: the state it is in, since which
    /// tick and for how long, and what the ground step measured of it on its
    /// last step. None when it does not carry `M`, or carries it inside a state
    /// its parent machine is not in.
    ///
    /// Both realms read it. In the client realm it is how a mod reads the body
    /// its player controls, whose step runs on that player's machine: on the
    /// body from [`Player::body`](crate::client::Player::body) the row is the
    /// one this client's step left, read on the tick it steps. Any other
    /// entity on a client answers its state with the speeds and ground of no
    /// step, as a chest does. In the server realm
    /// [`world::entities_in_states`](entities_in_states) reads many entities in one operation.
    ///
    /// ```
    /// use ironlark::client::prelude::*;
    /// # mod protocol {
    /// #     pub mod state_machine {
    /// #         ironlark::__declared_state_machine!(Fall, "fall", [Upright = "upright", Falling = "falling"]);
    /// #     }
    /// # }
    /// use protocol::state_machine::Fall;
    ///
    /// // The time that the body of this player is in a fall, if it falls.
    /// async fn falling_for() -> Result<Option<f32>> {
    ///     let Some(me) = session::local_player() else {
    ///         return Ok(None);
    ///     };
    ///     let Some(body) = me.body().await? else {
    ///         return Ok(None);
    ///     };
    ///     let Some(row) = body.state_row::<Fall>().await? else {
    ///         return Ok(None);
    ///     };
    ///     Ok((row.state == Fall::Falling).then_some(row.seconds_in_state))
    /// }
    /// ```
    ///
    /// # What refuses
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a machine no
    /// enabled mod declares. [`Gone`](crate::ErrorKind::Gone) for an entity
    /// that no longer exists. [`Other`](crate::ErrorKind::Other) with the
    /// host's sentence when the session has not started.
    pub fn state_row<M: StateMachine>(
        self,
    ) -> StateRowRead<
        M,
        (),
        impl HostOperation<StateRowReadInput, Output = Result<Option<StateRow<M>>>>,
    > {
        StateRowRead::new(self, M::resolved())
    }
}

/// Every entity carrying the machine `M` and now in one of `states`, each
/// with the time it has spent there and what the ground step measured of
/// it, lowest entity number first. Any mod may read any machine.
///
/// This is how a mod judges states from facts each tick: one read for the
/// things in the states it judges from, one
/// [`world::enter_state_of_each`](enter_state_of_each) for the moves it
/// decided. The host keeps each machine's carriers by state, so a read
/// costs by the rows it answers, never by the entities in the world.
///
/// `M` is the enum `declares!` mints from the mod's own
/// `[[declares.state-machine]]` block.
/// [`world::entities_in_states_of`](entities_in_states_of) reads a machine
/// that a different mod declares.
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
/// // Each entity in `Lid::Open` for more than 60 seconds goes to `Lid::Closed`.
/// async fn shut_the_old_ones() -> Result<()> {
///     let open = world::entities_in_states([Lid::Open]).await?;
///     let moves = open
///         .rows
///         .iter()
///         .filter(|row| row.seconds_in_state > 60.0)
///         .map(|row| StateMove { entity: row.entity, to: Lid::Closed, from: row.state });
///     for answer in world::enter_state_of_each(moves).await? {
///         if let Err(refusal) = answer {
///             log::warn!("a lid stayed open: {refusal}");
///         }
///     }
///     Ok(())
/// }
/// ```
///
/// # What refuses
///
/// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a machine no
/// enabled mod declares. [`Refused`](crate::ErrorKind::Refused) for an
/// empty list of states. [`Other`](crate::ErrorKind::Other) with the
/// host's sentence when the session has not started.
pub fn entities_in_states<M: StateMachine>(
    states: impl IntoIterator<Item = M>,
) -> InStatesRead<M, (), impl HostOperation<InStatesReadInput, Output = Result<InStates<M>>>> {
    InStatesRead::new(M::resolved(), ids_of(states))
}

/// Every entity carrying `machine` and now in one of `states`, as
/// [`world::entities_in_states`](entities_in_states) reads them, for a machine that a
/// different mod declares. The machine and its states are ids that
/// [`resolve::state_machine`](crate::server::resolve::state_machine) and
/// [`resolve::state`](crate::server::resolve::state) answer once by name.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The number of bodies in the state `airborne` of the movement machine of a different mod.
/// async fn airborne_count() -> Result<usize> {
///     let movement = resolve::state_machine("author:bodies/state-machine/movement")?;
///     let airborne = resolve::state(movement, "airborne")?;
///     Ok(world::entities_in_states_of(movement, [airborne]).await?.rows.len())
/// }
/// ```
///
/// # What refuses
///
/// [`NotDeclared`](crate::ErrorKind::NotDeclared) for an id this
/// session never gave. [`Refused`](crate::ErrorKind::Refused) for an
/// empty list of states, or a state of another machine than `machine`.
pub fn entities_in_states_of(
    machine: StateMachineId,
    states: impl IntoIterator<Item = StateId>,
) -> InStatesRead<
    StateId,
    (),
    impl HostOperation<InStatesReadInput, Output = Result<InStates<StateId>>>,
> {
    InStatesRead::new(Ok(machine), Ok(states.into_iter().collect()))
}

/// Moves many machines in one call: each [`StateMove`]'s entity enters
/// `to` on the machine `to` belongs to, as
/// [`enter_state`](Entity::enter_state) moves one, but only while that
/// machine is still in `from`, the state the move was decided on. One
/// answer per move, in their order: the state left, or the refusal
/// `enter_state` gives, or [`Stale`](crate::ErrorKind::Stale) for a machine
/// no longer in `from`, which is not moved.
///
/// More than 256 moves go to the host as several calls, which may land on
/// different ticks.
///
/// Both realms call it. On a body a player controls, the states its step
/// reads, those of a machine a `state-factors` record names or one
/// `held-inputs` moves, are that player's client's to decide: from the
/// server realm such a move answers
/// [`DecidedByPlayer`](crate::ErrorKind::DecidedByPlayer) and changes
/// nothing. From the client realm a mod moves only those states, on the
/// body its player controls and of machines no key moves; the move is taken
/// before the step of the player's next input, which carries it to the
/// host, so the body's own step and the host's agree on the tick it holds.
/// Any other move from the client realm answers
/// [`Refused`](crate::ErrorKind::Refused).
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
/// async fn open_all(chests: &[Entity]) -> Result<usize> {
///     let moves = chests
///         .iter()
///         .map(|chest| StateMove { entity: *chest, to: Lid::Open, from: Lid::Closed });
///     let answers = world::enter_state_of_each(moves).await?;
///     Ok(answers.iter().filter(|answer| answer.is_ok()).count())
/// }
/// ```
///
/// # What refuses
///
/// The whole call: [`NotDeclared`](crate::ErrorKind::NotDeclared)
/// for a state no enabled mod declares, and
/// [`Refused`](crate::ErrorKind::Refused) for a `from` of another machine
/// than its `to`. One move: what `enter_state` answers, `Stale`, and
/// `DecidedByPlayer` or `Refused` as above.
pub async fn enter_state_of_each<S: MachineState>(
    moves: impl IntoIterator<Item = StateMove<S>>,
) -> Result<Vec<Result<S>>> {
    let moves = moves.into_iter();
    let mut answers = Vec::with_capacity(moves.size_hint().0);
    let mut entities = Vec::with_capacity(ITEMS_PER_CALL);
    let mut to = Vec::with_capacity(ITEMS_PER_CALL);
    let mut from = Vec::with_capacity(ITEMS_PER_CALL);
    for state_move in moves {
        entities.push(state_move.entity);
        to.push(state_move.to.source().id()?);
        from.push(state_move.from.source().id()?);
        if entities.len() == ITEMS_PER_CALL {
            send_moves(&mut entities, &mut to, &mut from, &mut answers).await?;
        }
    }
    if !entities.is_empty() {
        send_moves(&mut entities, &mut to, &mut from, &mut answers).await?;
    }
    Ok(answers)
}

/// The id of each state, resolving each once.
fn ids_of<S: MachineState>(states: impl IntoIterator<Item = S>) -> Result<Vec<StateId>> {
    states
        .into_iter()
        .map(|state| state.source().id())
        .collect()
}

/// Sends one part of moves, emptying the columns, and keeps its answers.
async fn send_moves<S: MachineState>(
    entities: &mut Vec<Entity>,
    to: &mut Vec<StateId>,
    from: &mut Vec<StateId>,
    answers: &mut Vec<Result<S>>,
) -> Result<()> {
    let part = crate::host::entity_states::enter_state_of_each(
        std::mem::take(entities),
        std::mem::take(to),
        std::mem::take(from),
    )
    .await?;
    answers.extend(part.into_iter().map(|answer| {
        answer.and_then(|left| S::from_state_id(left).ok_or_else(|| not_a_variant(left)))
    }));
    Ok(())
}

/// Reads every part, each after the last entity of the one before, until a part holds less than
/// a call carries, making each row once.
pub(super) async fn read_all<S: MachineState, F: ComponentFields>(
    machine: StateMachineId,
    states: Vec<StateId>,
    row_fields: Option<AskedFields>,
) -> Result<InStates<S, F>> {
    let mut after = None;
    let mut read: Option<InStates<S, F>> = None;
    loop {
        let part = crate::host::entity_states::in_states::<S, F>(
            machine,
            &states,
            after,
            row_fields.as_ref(),
        )
        .await?;
        let full = part.rows.len() >= ITEMS_PER_CALL;
        after = part.last;
        match read.as_mut() {
            None => {
                read = Some(InStates {
                    rows: part.rows,
                    first_tick: part.tick,
                    last_tick: part.tick,
                })
            }
            Some(read) => {
                read.rows.extend(part.rows);
                read.last_tick = part.tick;
            }
        }
        if !full || after.is_none() {
            break;
        }
    }
    read.ok_or_else(|| Error::new(0, "the read answered no part".to_string(), Vec::new()))
}
