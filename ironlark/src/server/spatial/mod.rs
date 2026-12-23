//! The functions that find the items in the world.
//!
//! The hook `on_contact` tells a mod when an item touched it. These functions
//! operate in the opposite direction: the mod finds the items when it must
//! know them, and does not wait for a touch.
//!
//! [`raycast`] gives the first item on a line. A line down from above a point
//! gives the ground there, thus a mod can put an item on ground that it did not
//! make. A line to a player tells if an item stops that line. [`intersections`]
//! gives each item in the world that a [`Shape`] touches, also the body of a
//! player and the entities of other mods.
//!
//! You make the function, and then you use `.await` on it, the same as a spawn.
//! A list of entities to ignore that is longer than 1024 gets an error. When
//! the host cannot give a result, the function gives an error, thus an empty
//! world is not the same as an error.
//!
//! Each function goes into the host and back. Thus the time of many functions
//! is the number of functions, not the work in them. Do not use one
//! function for each player at each tick.
//!
//! ```
//! // This line imports `Vec3`, `Entity`, `SpawnPoint` and `spatial`.
//! use ironlark::server::prelude::*;
//! # mod protocol { ironlark::declares!("doctest/mod.toml"); }
//!
//! // This puts an item on ground that this mod did not make. It does a `raycast`
//! // down from above the point, and reads the height from the hit. `declares!` makes
//! // `archetype::Door` from the `[[declares.archetype]]` block of this mod.
//! async fn put_a_door_at(x: f32, z: f32) {
//!     let above = Vec3::new(x, 50.0, z);
//!     let down = Vec3::new(0.0, -1.0, 0.0);
//!     let Ok(Some(hit)) = spatial::raycast(above, down, 100.0).exclude_every_entity().await else {
//!         log::warn!("no ground below ({x}, {z}) in 100 metres");
//!         return;
//!     };
//!     let at = SpawnPoint { position: hit.position, yaw: 0.0 };
//!     if let Err(e) = Entity::spawn(protocol::archetype::Door, at).await {
//!         log::error!("no door in this session: {e}");
//!     }
//! }
//! ```

#[cfg(doc)]
use super::shape::Shape;

mod exclude;
mod intersections;
mod raycast;

pub use intersections::{Intersections, intersections};
pub use raycast::{RayHit, Raycast, raycast};

pub(crate) use exclude::Exclude;
pub(crate) use intersections::IntersectionsInput;
pub(crate) use raycast::RaycastInput;
