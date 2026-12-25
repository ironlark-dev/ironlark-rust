//! The components that the engine gives to each mod, as items.
//!
//! A component of the engine is a set of fields that the engine keeps on an entity: its
//! position, its color, its label. `engine` has one item for each component, such as
//! [`Transform`], and one `mod` with the fields of each component, such as [`transform`]. They
//! are the same types that `declares!` makes for a component of a mod. Thus the same functions
//! read and write them:
//!
//! - [`Entity::set_component`](crate::Entity::set_component) writes many fields in one host
//!   operation.
//! - [`Entity::get_component`](crate::Entity::get_component) reads all fields in one host
//!   operation.
//! - [`Entity::field`](crate::Entity::field) and
//!   [`Entity::set_field`](crate::Entity::set_field) read and write one field.
//!
//! The SDK finds the number of each component and field at the first use, and keeps it. A mod
//! writes no name as a text.
//!
//! ```
//! use ironlark::server::prelude::*;
//!
//! // `engine` comes from the `prelude` of the two halves. A door turns open, and its sign
//! // shows a text.
//! async fn open(door: Entity, sign: Entity, turned: Quat) -> Result<()> {
//!     door.set_component(engine::Transform).rotation(turned).await?;
//!     sign.set_component(engine::Label)
//!         .text("open".to_string())
//!         .through_walls(true)
//!         .await
//! }
//! ```
//!
//! The page of [`Entity::set_component`](crate::Entity::set_component) gives the rule of a
//! write. The client half reads these
//! components, and only the server half writes them.

ironlark_macros::engine_components! {
    /// The position, the turn and the dimensions of an entity.
    ///
    /// For the body of a player, the engine reads and writes the position of the body that
    /// moves with the player. Thus a write of `translation` moves a body to a different position
    /// immediately.
    component transform {
        /// The position of the entity in the world. A value of `1.0` is 1 m.
        translation: Vec3 = [0.0, 0.0, 0.0],
        /// The turn of the entity in the world.
        rotation: Quat = [0.0, 0.0, 0.0, 1.0],
        /// The dimensions of the model, one value for each of `x`, `y` and `z`. `1.0` for the
        /// three is the model as its author made it. The collider of the entity keeps its
        /// dimensions.
        scale: Vec3 = [1.0, 1.0, 1.0],
    }

    /// The color of the surface of an entity and of each part of its model.
    ///
    /// A write on the first entity of a model paints all the model. To paint one part, get the
    /// part with `Entity::part`, and write on it. The first write on an entity makes a copy of
    /// its material, thus the other entities of the same archetype keep their color. An entity
    /// with no model gives an error.
    component material {
        /// The color, in sRGB. An `a` of `1.0` is a full color, and `0.0` is no color.
        base_color: Rgba = [1.0, 1.0, 1.0, 1.0],
    }

    /// One line of text above an entity.
    ///
    /// An entity has no label before the first write. The first write adds the label with the
    /// start values and the fields of the write. While the label has a value that is not its
    /// start value, only the mod that wrote it can change it. A write of all start values
    /// removes the label, and then a different mod can write it.
    component label {
        /// The text. An empty text shows no line. A text has 256 bytes or less and no line
        /// break. A text that is not empty has a sign that a player can see.
        text: String = "",
        /// The position of the text from the zero point of the entity, along `x`, `y` and `z` of
        /// the world. A value of `1.0` is 1 m. The text does not turn with the entity.
        offset: Vec3 = [0.0, 1.2, 0.0],
        /// The distance from the view of the player after which the text does not show. A value
        /// of `1.0` is 1 m. `0.0` keeps the label and shows no text.
        max_distance: f32 = 30.0,
        /// The distance in which the text becomes clear before `max_distance`. A value of
        /// `1.0` is 1 m.
        fade: f32 = 5.0,
        /// `true` shows the text through the objects in front of it. Then a player can find the
        /// entity from a long distance. Do not set it for the body of a player, because then each
        /// player sees where that player is.
        through_walls: bool = false,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_engine_field_has_the_name_that_the_engine_knows() {
        assert_eq!(super::label::ThroughWalls.name(), "through_walls");
        assert_eq!(super::label::MaxDistance.name(), "max_distance");
    }
}
