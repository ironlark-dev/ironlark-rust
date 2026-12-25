//! The entities in the world, as the client half reads them and moves their states.
//!
//! Each function reads or moves many entities. A function on one [`Entity`](crate::Entity)
//! is a method of that entity. A client half moves only the states of the body
//! that its player controls.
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
//! // The number of open lids. `world` comes from the `prelude` import above.
//! async fn open_lids() -> Result<usize> {
//!     Ok(world::entities_in_states([Lid::Open]).await?.rows.len())
//! }
//! ```

pub use crate::entity_states::verbs::{
    enter_state_of_each, entities_in_states, entities_in_states_of,
};
