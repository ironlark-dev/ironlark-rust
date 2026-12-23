//! A read by state. It operates when the mod uses `.await` on it.

use core::future::IntoFuture;
use core::marker::PhantomData;

use super::verbs::read_all;
use super::{AskedFields, InStates, StateRow};
use crate::declared_component::{ComponentFields, DeclaredComponent};
use crate::error::Result;
use crate::ids::{StateId, StateMachineId};
use crate::protocol::MachineState;
use crate::{Entity, HostOperation};

/// The entities in some states of one machine. The read operates at `.await`.
///
/// [`world::entities_in_states`](crate::server::world::entities_in_states) and
/// [`world::entities_in_states_of`](crate::server::world::entities_in_states_of) make it. With no other step, each row has
/// the state and the facts of the body. [`with`](InStatesRead::with) adds the fields of one
/// component to each row, in the same operation.
#[must_use = "the read goes out when awaited"]
pub struct InStatesRead<S, F, Op> {
    input: InStatesReadInput,
    operation: Op,
    rows: PhantomData<fn() -> (S, F)>,
}

#[doc(hidden)]
pub struct InStatesReadInput {
    machine: Result<StateMachineId>,
    states: Result<Vec<StateId>>,
    row_fields: Option<Result<AskedFields>>,
}

impl<S: MachineState> InStatesRead<S, (), ()> {
    pub(super) fn new(
        machine: Result<StateMachineId>,
        states: Result<Vec<StateId>>,
    ) -> InStatesRead<S, (), impl HostOperation<InStatesReadInput, Output = Result<InStates<S>>>>
    {
        InStatesRead {
            input: InStatesReadInput {
                machine,
                states,
                row_fields: None,
            },
            operation: read_in_states::<S, ()>,
            rows: PhantomData,
        }
    }
}

impl<S: MachineState, Op> InStatesRead<S, (), Op> {
    /// Each row also gets the fields of `component` on its entity.
    ///
    /// Each value is the value of the entity. If the entity has no value, it is the start value
    /// of its body type or the declared value. A decision that compares a fact with a value of
    /// the body reads the two in this one operation. Thus no read goes out for each body.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// # mod machines {
    /// #     ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
    /// # }
    /// use machines::Lid;
    /// use protocol::{component, fall};
    ///
    /// // Find the entities in `Lid::Open` for more seconds than their drop height.
    /// async fn open_too_long() -> Result<Vec<Entity>> {
    ///     let open = world::entities_in_states([Lid::Open]).with(component::Fall).await?;
    ///     Ok(open
    ///         .rows
    ///         .iter()
    ///         .filter(|row| row.seconds_in_state > row.field(fall::DropHeight))
    ///         .map(|row| row.entity)
    ///         .collect())
    /// }
    /// ```
    ///
    /// The `.await` gives [`NotDeclared`](crate::ErrorKind::NotDeclared) for a component
    /// that no enabled mod declares.
    #[allow(clippy::type_complexity)]
    pub fn with<C: DeclaredComponent>(
        self,
        component: C,
    ) -> InStatesRead<
        S,
        C::Fields,
        impl HostOperation<InStatesReadInput, Output = Result<InStates<S, C::Fields>>>,
    > {
        InStatesRead {
            input: InStatesReadInput {
                row_fields: Some(AskedFields::of(component)),
                ..self.input
            },
            operation: read_in_states::<S, C::Fields>,
            rows: PhantomData,
        }
    }
}

impl<S, F, Op: HostOperation<InStatesReadInput>> IntoFuture for InStatesRead<S, F, Op> {
    type Output = Op::Output;
    type IntoFuture = Op::Future;

    fn into_future(self) -> Op::Future {
        self.operation.start(self.input)
    }
}

async fn read_in_states<S: MachineState, F: ComponentFields>(
    input: InStatesReadInput,
) -> Result<InStates<S, F>> {
    let row_fields = input.row_fields.transpose()?;
    read_all(input.machine?, input.states?, row_fields).await
}

/// The row of one entity for one machine. The read operates at `.await`.
///
/// [`Entity::state_row`] makes it. With no other step, the row has the state and the facts of
/// the body. [`with`](StateRowRead::with) adds the fields of one component to the row, in the
/// same operation.
#[must_use = "the read goes out when awaited"]
pub struct StateRowRead<M, F, Op> {
    input: StateRowReadInput,
    operation: Op,
    row: PhantomData<fn() -> (M, F)>,
}

#[doc(hidden)]
pub struct StateRowReadInput {
    entity: Entity,
    machine: Result<StateMachineId>,
    row_fields: Option<Result<AskedFields>>,
}

impl<M: MachineState> StateRowRead<M, (), ()> {
    pub(crate) fn new(
        entity: Entity,
        machine: Result<StateMachineId>,
    ) -> StateRowRead<
        M,
        (),
        impl HostOperation<StateRowReadInput, Output = Result<Option<StateRow<M>>>>,
    > {
        StateRowRead {
            input: StateRowReadInput {
                entity,
                machine,
                row_fields: None,
            },
            operation: read_state_row::<M, ()>,
            row: PhantomData,
        }
    }
}

impl<M: MachineState, Op> StateRowRead<M, (), Op> {
    /// The row also gets the fields of `component` on the entity.
    ///
    /// Each value is the value of the entity. If the entity has no value, it is the start value
    /// of its body type or the declared value.
    ///
    /// ```
    /// use ironlark::client::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// # mod machines {
    /// #     ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
    /// # }
    /// use machines::Lid;
    /// use protocol::{component, fall};
    ///
    /// // Read the drop height of the body of this player, with its `Lid` row.
    /// async fn own_drop_height() -> Result<Option<f32>> {
    ///     let Some(me) = session::local_player() else {
    ///         return Ok(None);
    ///     };
    ///     let Some(body) = me.body().await? else {
    ///         return Ok(None);
    ///     };
    ///     let row = body.state_row::<Lid>().with(component::Fall).await?;
    ///     Ok(row.map(|row| row.field(fall::DropHeight)))
    /// }
    /// ```
    ///
    /// The `.await` gives [`NotDeclared`](crate::ErrorKind::NotDeclared) for a component
    /// that no enabled mod declares.
    #[allow(clippy::type_complexity)]
    pub fn with<C: DeclaredComponent>(
        self,
        component: C,
    ) -> StateRowRead<
        M,
        C::Fields,
        impl HostOperation<StateRowReadInput, Output = Result<Option<StateRow<M, C::Fields>>>>,
    > {
        StateRowRead {
            input: StateRowReadInput {
                row_fields: Some(AskedFields::of(component)),
                ..self.input
            },
            operation: read_state_row::<M, C::Fields>,
            row: PhantomData,
        }
    }
}

impl<M, F, Op: HostOperation<StateRowReadInput>> IntoFuture for StateRowRead<M, F, Op> {
    type Output = Op::Output;
    type IntoFuture = Op::Future;

    fn into_future(self) -> Op::Future {
        self.operation.start(self.input)
    }
}

async fn read_state_row<M: MachineState, F: ComponentFields>(
    input: StateRowReadInput,
) -> Result<Option<StateRow<M, F>>> {
    let row_fields = input.row_fields.transpose()?;
    crate::host::entity_states::state_row(input.entity, input.machine?, row_fields.as_ref()).await
}
