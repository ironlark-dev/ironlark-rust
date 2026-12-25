use super::Entity;
use crate::engine::{label, material, transform};
use crate::error::Result;
use crate::math::{Quat, Rgba, Vec3};

/// The short forms for one field of a component of the engine.
///
/// Each short form is one [`set_field`](Entity::set_field) or [`field`](Entity::field) on a
/// field of [`engine`](crate::engine). Thus it gives the same result as
/// [`set_component`](Entity::set_component) with one field, with one host operation. To write two
/// fields of one component, use one `set_component` with the two fields. Two short forms are two
/// host operations.
impl Entity {
    /// The position of the entity in the world. A value of `1.0` is 1 m.
    ///
    /// For the body of a player, the engine gives the position of the body that moves with the
    /// player. The read is one host operation. A mod that put an item at a position knows the
    /// position, and a read is not necessary.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A lift reads where its cabin is.
    /// async fn height(cabin: Entity) -> Result<f32> {
    ///     Ok(cabin.translation().await?.y)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`get_component`](Entity::get_component).
    pub async fn translation(self) -> Result<Vec3> {
        self.field(transform::Translation).await
    }

    /// Moves the entity to a position in the world. A value of `1.0` is 1 m.
    ///
    /// The position is the full position, not a step. A mod that moves an item each tick writes
    /// the new position each tick. A player can push the item while it moves, because its collider
    /// moves with it. For the body of a player, the engine moves the body that moves with the
    /// player. Thus this function also sends a body to a different position. The rule of the write
    /// is on the page of [`set_component`](Entity::set_component).
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A lift moves its cabin up by one step.
    /// async fn up(cabin: Entity, step: f32) -> Result<()> {
    ///     let at = cabin.translation().await?;
    ///     cabin.set_translation(Vec3::new(at.x, at.y + step, at.z)).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`set_component`](Entity::set_component).
    pub async fn set_translation(self, translation: Vec3) -> Result<()> {
        self.set_field(transform::Translation, translation).await
    }

    /// Turns the entity in the world.
    ///
    /// The turn is the full turn, not a step. To move and turn the entity in one host operation,
    /// use [`set_component`](Entity::set_component) with `translation` and `rotation`.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A door turns to its open position. The mod keeps that turn in `open`.
    /// async fn open_the_door(door: Entity, open: Quat) -> Result<()> {
    ///     door.set_rotation(open).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`set_component`](Entity::set_component).
    pub async fn set_rotation(self, rotation: Quat) -> Result<()> {
        self.set_field(transform::Rotation, rotation).await
    }

    /// Changes the dimensions of the model, one value for each of `x`, `y` and `z`.
    ///
    /// `Vec3::new(1.0, 1.0, 1.0)` is the model as its author made it. Three equal values keep its shape.
    /// The collider of the entity keeps its dimensions. Thus a player touches a larger item at
    /// its first dimensions.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A lamp becomes two times larger.
    /// async fn grow(lamp: Entity) -> Result<()> {
    ///     lamp.set_scale(Vec3::new(2.0, 2.0, 2.0)).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`set_component`](Entity::set_component).
    pub async fn set_scale(self, scale: Vec3) -> Result<()> {
        self.set_field(transform::Scale, scale).await
    }

    /// Writes the one line of text above this entity.
    ///
    /// The first write adds the component `label` with its start values.
    /// [`engine::label`](crate::engine::label) has the other fields of the label. An empty text
    /// removes the line.
    ///
    /// A mod can write a label on an entity that it made, and on each entity of an archetype
    /// that it declares. To write it on the body of a player, the mod gives `label` in
    /// `body-permissions` of `[mod]` in its manifest. While the label has a value that is not its
    /// start value, only the mod that wrote it can change it (refer to
    /// [`set_component`](Entity::set_component)).
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A quiz shows the score above the table.
    /// async fn show_score(table: Entity, score: u32) -> Result<()> {
    ///     table.set_label(&format!("score: {score}")).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`set_component`](Entity::set_component). A text has 256 bytes or less, no
    /// line break, and a sign that a player can see if it is not empty.
    pub async fn set_label(self, text: &str) -> Result<()> {
        self.set_field(label::Text, text.to_string()).await
    }

    /// Shows the label of this entity through the objects in front of it.
    ///
    /// Then a player can find the entity from a long distance. Do not use it above the body of a
    /// player, because then each player sees where that player is.
    /// [`hide_label_behind_walls`](Entity::hide_label_behind_walls) sets the start value
    /// again.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // The door of the exit shows its label through the walls.
    /// async fn mark_the_exit(door: Entity) -> Result<()> {
    ///     door.set_label("exit").await?;
    ///     door.show_label_through_walls().await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`set_label`](Entity::set_label).
    pub async fn show_label_through_walls(self) -> Result<()> {
        self.set_field(label::ThroughWalls, true).await
    }

    /// Shows the label of this entity only when no object is in front of it. This is the start
    /// value.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // The exit is open, thus its label shows only near it.
    /// async fn unmark_the_exit(door: Entity) -> Result<()> {
    ///     door.hide_label_behind_walls().await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`set_label`](Entity::set_label).
    pub async fn hide_label_behind_walls(self) -> Result<()> {
        self.set_field(label::ThroughWalls, false).await
    }

    /// Paints the surface of the entity and of each part of its model.
    ///
    /// A color shows a condition with no text. Each value of the color must be a number, not `NaN`. A write of the color that the surface
    /// has at this time sends no message. To paint one part of a model, get the part with
    /// [`part`](Entity::part), and paint it. The first write makes a copy of the material, thus
    /// the other entities of the same archetype keep their color.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A door becomes red when it is locked.
    /// async fn lock(door: Entity) -> Result<()> {
    ///     door.set_base_color(Rgba { r: 0.9, g: 0.2, b: 0.15, a: 1.0 }).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`set_component`](Entity::set_component). An entity with no model gives an
    /// error.
    pub async fn set_base_color(self, color: Rgba) -> Result<()> {
        self.set_field(material::BaseColor, color).await
    }
}
