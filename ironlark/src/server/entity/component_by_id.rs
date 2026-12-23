use core::future::IntoFuture;

#[cfg(doc)]
use super::Value;
use super::{Entity, Field};
use crate::HostOperation;
use crate::declared_component::FieldType;
use crate::error::Result;
use crate::ids::{ComponentId, FieldId};

impl Entity {
    /// Writes fields of one component on this entity by their numbers, in one host operation.
    ///
    /// Use it for a component of a different mod that the code knows only by its name as a text.
    /// [`resolve::component`](crate::server::resolve::component) and
    /// [`resolve::field`](crate::server::resolve::field) give the numbers. Do that one time, for
    /// example in `init`, and keep the numbers. For a component as an item, use
    /// [`set_component`](Entity::set_component). It has no numbers and one method for each field.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A door writes the field `glow` of the component `acme:lamps/component/bulb`. The
    /// // mod `acme:lamps` declares it, and the door mod has only its name. `resolve`,
    /// // `ComponentId` and `FieldId` come from the `prelude`.
    /// ironlark::state! {
    ///     static BULB: Option<(ComponentId, FieldId)> = None;
    /// }
    ///
    /// // The `init` hook of the door starts this function one time.
    /// fn find_the_bulb() -> Result<()> {
    ///     let bulb = resolve::component("acme:lamps/component/bulb")?;
    ///     let glow = resolve::field(bulb, "glow")?;
    ///     BULB.set(Some((bulb, glow)));
    ///     Ok(())
    /// }
    ///
    /// async fn light(lamp: Entity) -> Result<()> {
    ///     let Some((bulb, glow)) = BULB.get() else {
    ///         return Ok(());
    ///     };
    ///     lamp.set_component_by_id(bulb).field(glow, 0.8).await
    /// }
    /// ```
    ///
    /// The rule and the errors are the same as for [`set_component`](Entity::set_component).
    /// Also, a field number of a different component gives
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared). Two values for one field give
    /// [`Other`](crate::ErrorKind::Other).
    pub fn set_component_by_id(
        self,
        component: ComponentId,
    ) -> ComponentWriteById<impl HostOperation<ComponentWriteByIdInput, Output = Result<()>>> {
        ComponentWriteById {
            input: ComponentWriteByIdInput {
                entity: self,
                component,
                fields: Vec::new(),
            },
            operation: write_component_by_id,
        }
    }

    /// Reads fields of one component of this entity by their numbers, in one host operation.
    ///
    /// Use it for a component of a different mod that the code knows only by its name as a text.
    /// For a component as an item, use [`get_component`](Entity::get_component). The two halves
    /// can read each entity, with no rule.
    ///
    /// The reply has one [`Field`] for each number, in the same sequence. Each [`Value`] has the
    /// type of its field.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // A quiz reads the text of a sign of a different mod. The mod found the two numbers
    /// // with `resolve` in `init`. `Entity`, `Value` and the two number types come from the
    /// // `prelude`.
    /// async fn read_the_sign(sign: Entity, board: ComponentId, text: FieldId) -> Result<String> {
    ///     let fields = sign.get_component_by_id(board, &[text]).await?;
    ///     match fields.into_iter().next().map(|field| field.value) {
    ///         Some(Value::Text(line)) => Ok(line),
    ///         _ => Ok(String::new()),
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Gone`](crate::ErrorKind::Gone): the entity is not in the world.
    /// - [`Unavailable`](crate::ErrorKind::Unavailable): the entity is a part, and its model
    ///   changes at this time.
    /// - [`NotDeclared`](crate::ErrorKind::NotDeclared): the session does not have a number, or
    ///   a field number is of a different component.
    /// - [`Other`](crate::ErrorKind::Other): the component or the entity does not have the
    ///   field. Also, the engine type of the field is not one of the six types of [`Value`].
    pub async fn get_component_by_id(
        self,
        component: ComponentId,
        fields: &[FieldId],
    ) -> Result<Vec<Field>> {
        crate::host::entity::get_component(
            self,
            component,
            fields.iter().map(|field| field.number()),
        )
        .await
    }
}

/// A write of fields of one component by their numbers, from
/// [`Entity::set_component_by_id`].
///
/// Each [`field`](ComponentWriteById::field) adds one field and its value. The `.await` writes
/// all the fields in one host operation.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // A lift sets two fields of a component of a different mod. The mod found the numbers
/// // with `resolve` in `init`.
/// async fn stop(cabin: Entity, brake: ComponentId, force: FieldId, on: FieldId) -> Result<()> {
///     cabin.set_component_by_id(brake).field(force, 1.0).field(on, true).await
/// }
/// ```
#[must_use = "a write changes nothing until its `.await`"]
pub struct ComponentWriteById<Op> {
    input: ComponentWriteByIdInput,
    operation: Op,
}

#[doc(hidden)]
pub struct ComponentWriteByIdInput {
    entity: Entity,
    component: ComponentId,
    fields: Vec<Field>,
}

impl<Op> ComponentWriteById<Op> {
    /// Adds the field `field` with `value` to this write. `value` is one of the six types of a
    /// field: `f32`, `bool`, `String`, [`Vec3`](crate::Vec3), [`Quat`](crate::Quat) or
    /// [`Rgba`](crate::Rgba).
    pub fn field<V: FieldType>(mut self, field: FieldId, value: V) -> Self {
        self.input.fields.push(Field {
            field,
            value: value.into_value(),
        });
        self
    }
}

impl<Op: HostOperation<ComponentWriteByIdInput>> IntoFuture for ComponentWriteById<Op> {
    type Output = Op::Output;
    type IntoFuture = Op::Future;

    fn into_future(self) -> Op::Future {
        self.operation.start(self.input)
    }
}

async fn write_component_by_id(input: ComponentWriteByIdInput) -> Result<()> {
    crate::host::entity::set_component(input.entity, input.component, input.fields).await
}
