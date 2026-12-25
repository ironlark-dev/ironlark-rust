//! What a move of a state machine takes and answers: a state of the enum a machine block mints,
//! or an id.

use crate::error::{Error, Result};
use crate::ids::{StateId, StateMachineId};

/// What [`Entity::enter_state`](crate::Entity::enter_state) takes as
/// the state to enter, and the type it answers the state left in: a variant of
/// the enum `declares!` mints from a state machine block, or a [`StateId`]
/// from [`resolve::state`](crate::server::resolve::state) for another mod's
/// machine. Never a bare string.
///
/// A `[[declares.state-machine]]` block with `id = "lid"` and
/// `states = ["closed", "open"]` mints `state_machine::Lid` with the variants
/// `Closed` and `Open`. The enum resolves its machine and every one of its
/// states once, on its first use, and then moves on ids alone.
///
/// The listing writes out what `declares!` mints for that block, so the page
/// compiles without the manifest. A mod writes `ironlark::declares!()` for its own
/// `mod.toml` instead, and the enum arrives already made.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol {
/// #     pub mod state_machine {
/// #         ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
/// #     }
/// # }
/// // `protocol` is `ironlark::declares!("../mod.toml")` for a manifest with this
/// // block:
/// //
/// // `[[declares.state-machine]]`
/// // `id = "lid"`
/// // `states = ["closed", "open"]`
/// // `starts-in = "closed"`
/// // `transitions = [{ from = ["closed"], to = ["open"] }]`
/// //
/// // It makes `state_machine::Lid`. `Entity` and `Result` come from the `prelude`.
/// use protocol::state_machine::Lid;
///
/// async fn open(chest: &Entity) -> Result<Lid> {
///     // Gives the state that `chest` went out of, as a `Lid`.
///     chest.enter_state(Lid::Open).await
/// }
/// ```
///
/// # What refuses
///
/// The trait only says which of the two forms the caller holds. A machine or a
/// state no enabled mod declares refuses at the first move, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared).
pub trait MachineState: Copy {
    /// Where its id comes from. Generated, not written by hand.
    #[doc(hidden)]
    fn source(self) -> StateSource;
    /// The state `id` names, as this type; none for a state this type has no variant for.
    #[doc(hidden)]
    fn from_state_id(id: StateId) -> Option<Self>;
}

/// A machine whose states are an enum `declares!` mints, as
/// [`Entity::current_state`](crate::Entity::current_state) reads it.
///
/// The enum is the machine. Reading it names no machine and no string, only
/// the type, and the answer is one of its variants.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol {
/// #     pub mod state_machine {
/// #         ironlark::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);
/// #     }
/// # }
/// // `declares!("../mod.toml")` makes `protocol::state_machine::Lid` from the block
/// // `[[declares.state-machine]]` in the `mod.toml` of the mod, with `id = "lid"`
/// // and `states = ["closed", "open"]`.
/// use protocol::state_machine::Lid;
///
/// async fn is_open(chest: &Entity) -> Result<bool> {
///     let lid = chest.current_state::<Lid>().await?;
///     Ok(lid == Some(Lid::Open))
/// }
/// ```
///
/// # What refuses
///
/// A machine no enabled mod declares refuses at the first read, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared).
pub trait StateMachine: MachineState {
    /// The session's id for the machine, resolved on first use and kept.
    #[doc(hidden)]
    fn resolved() -> Result<StateMachineId>;
}

/// How a [`MachineState`] reaches its id. Not a surface an author names.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum StateSource {
    /// Already resolved.
    Ready(StateId),
    /// The state at `position` among a minted machine's states, its id resolved by `resolve`.
    Lazy {
        resolve: fn(usize) -> Result<StateId>,
        position: usize,
    },
}

impl StateSource {
    /// The id, resolving it now if the machine has not yet.
    pub(crate) fn id(self) -> Result<StateId> {
        match self {
            Self::Ready(id) => Ok(id),
            Self::Lazy { resolve, position } => resolve(position),
        }
    }
}

impl MachineState for StateId {
    fn source(self) -> StateSource {
        StateSource::Ready(self)
    }

    fn from_state_id(id: StateId) -> Option<Self> {
        Some(id)
    }
}

/// A minted machine's ids: the machine's, and one per state in the order its block writes them.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct ResolvedStates<const N: usize> {
    pub machine: StateMachineId,
    pub states: [StateId; N],
}

/// The body of a minted machine's resolve: the cell, then the host, once per machine.
#[doc(hidden)]
pub fn resolve_states_once<const N: usize>(
    cell: &crate::State<Option<ResolvedStates<N>>>,
    machine: &'static str,
    states: [&'static str; N],
) -> Result<ResolvedStates<N>> {
    crate::protocol::resolved::resolve_once(cell, || {
        let machine = crate::shared::resolve::state_machine(machine)?;
        let mut ids = [StateId(0); N];
        for (id, name) in ids.iter_mut().zip(states) {
            *id = crate::shared::resolve::state(machine, name)?;
        }
        Ok(ResolvedStates {
            machine,
            states: ids,
        })
    })
}

/// The id of the state at `position`, once the machine has resolved.
#[doc(hidden)]
pub fn state_at<const N: usize>(resolved: ResolvedStates<N>, position: usize) -> Result<StateId> {
    resolved.states.get(position).copied().ok_or_else(|| {
        Error::new(
            0,
            format!("a minted machine has no state at {position}"),
            Vec::new(),
        )
    })
}

/// The variant of `variants` whose id is `id`; none for a state of another machine.
#[doc(hidden)]
pub fn variant_of<S: Copy, const N: usize>(
    variants: [S; N],
    resolved: ResolvedStates<N>,
    id: StateId,
) -> Option<S> {
    resolved
        .states
        .iter()
        .position(|state| *state == id)
        .and_then(|position| variants.get(position).copied())
}

/// The enum a `[[declares.state-machine]]` block mints, with its resolve. Written by
/// `declares!`, not by hand.
#[doc(hidden)]
#[macro_export]
macro_rules! __declared_state_machine {
    ($machine:ident, $name:literal, [$($state:ident = $state_name:literal),+ $(,)?]) => {
        #[doc = concat!("The states of the state machine `", $name, "`, as `Entity::enter_state` takes them.")]
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum $machine {
            $(
                #[doc = concat!("The state `", $state_name, "`.")]
                $state,
            )+
        }

        impl $machine {
            const VARIANTS: [$machine; [$($machine::$state),+].len()] = [$($machine::$state),+];

            fn resolved_states()
                -> $crate::Result<$crate::protocol::ResolvedStates<{ $machine::VARIANTS.len() }>>
            {
                $crate::state! {
                    static IDS: ::core::option::Option<
                        $crate::protocol::ResolvedStates<{ $machine::VARIANTS.len() }>,
                    > = ::core::option::Option::None;
                }
                $crate::protocol::resolve_states_once(&IDS, $name, [$($state_name),+])
            }
        }

        impl $crate::protocol::MachineState for $machine {
            fn source(self) -> $crate::protocol::StateSource {
                $crate::protocol::StateSource::Lazy {
                    resolve: |position| {
                        $crate::protocol::state_at(Self::resolved_states()?, position)
                    },
                    position: self as usize,
                }
            }

            fn from_state_id(id: $crate::StateId) -> ::core::option::Option<Self> {
                let resolved = Self::resolved_states().ok()?;
                $crate::protocol::variant_of(Self::VARIANTS, resolved, id)
            }
        }

        impl $crate::protocol::StateMachine for $machine {
            fn resolved() -> $crate::Result<$crate::StateMachineId> {
                Self::resolved_states().map(|resolved| resolved.machine)
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::resolve;

    crate::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);

    fn resolved(name: &str) -> StateId {
        let lid = match resolve::state_machine("lid") {
            Ok(lid) => lid,
            Err(error) => panic!("the lid resolves: {error}"),
        };
        match resolve::state(lid, name) {
            Ok(id) => id,
            Err(error) => panic!("{name} resolves: {error}"),
        }
    }

    #[test]
    fn a_minted_state_resolves_to_its_own_id_and_back() {
        let open = resolved("open");
        assert_eq!(Lid::Open.source().id().ok(), Some(open));
        assert!(Lid::from_state_id(open) == Some(Lid::Open));
        assert!(Lid::from_state_id(resolved("closed")) == Some(Lid::Closed));
        assert_eq!(Lid::resolved().ok(), resolve::state_machine("lid").ok());
    }

    #[test]
    fn a_state_of_another_machine_is_refused_as_an_answer() {
        let elsewhere =
            match resolve::state_machine("lamp").and_then(|lamp| resolve::state(lamp, "on")) {
                Ok(id) => id,
                Err(error) => panic!("the lamp resolves: {error}"),
            };
        assert!(Lid::from_state_id(elsewhere).is_none());
    }
}
