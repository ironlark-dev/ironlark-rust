#[cfg(doc)]
use super::Value;
use super::{Entity, Field};
use crate::HostOperation;
use crate::declared_component::{ComponentFields, DeclaredComponent, fields_from};
use crate::error::Result;
use crate::ids::FieldId;

impl Entity {
    /// Writes fields of one component on this entity, in one host operation.
    ///
    /// `component` is a component as an item: `component::Fall` from `declares!`, or
    /// [`engine::Transform`](crate::engine::Transform) and the other components of the engine. The write has one
    /// method for each field of the component. The `.await` writes all the fields that the
    /// methods set, with one host operation and no text.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// // In your mod, `declares!` makes `component::Fall` from the block
    /// // `[[declares.component]]` with `id = "fall"` in `mod.toml`. `engine` comes from
    /// // the `prelude`.
    /// use protocol::component;
    ///
    /// // A lift moves its cabin and turns it, in one host operation.
    /// async fn move_cabin(cabin: Entity, height: f32, turn: Quat) -> Result<()> {
    ///     cabin
    ///         .set_component(engine::Transform)
    ///         .translation(Vec3::new(0.0, height, 0.0))
    ///         .rotation(turn)
    ///         .await
    /// }
    ///
    /// // A component of the mod has the same write.
    /// async fn harden(cabin: Entity) -> Result<()> {
    ///     cabin.set_component(component::Fall).drop_height(6.0).await
    /// }
    /// ```
    ///
    /// The short forms [`set_translation`](Entity::set_translation),
    /// [`set_rotation`](Entity::set_rotation), [`set_scale`](Entity::set_scale),
    /// [`set_base_color`](Entity::set_base_color), [`set_label`](Entity::set_label) and
    /// [`set_field`](Entity::set_field) give the same result as this write with one field. For a
    /// component of a different mod that the code knows only by its numbers, use
    /// [`set_component_by_id`](Entity::set_component_by_id).
    ///
    /// The host does not send a field that has the value that the entity has at this time. A
    /// write that changes no value sends no message. The body of a player is different: the host
    /// sends each field of its position and turn.
    ///
    /// # The rule of a write
    ///
    /// The host examines the rule at each write. A mod can write on an entity in four conditions,
    /// in this sequence:
    ///
    /// - The mod made the entity with [`Entity::spawn`]. Thus a mod moves and paints its items,
    ///   and a gamemode moves the bodies that it made at all times.
    /// - The mod declares the archetype of the entity. The archetype of the body of a player is
    ///   of the host, thus this condition does not apply to a body.
    /// - The entity is the body of a player, and that player did an act on this mod a short time
    ///   before. Refer to the subsequent list.
    /// - The entity is the body of a player, and the mod gives this component in the list
    ///   `body-permissions` of `[mod]` in its manifest. `label` is a component for a body. Thus a
    ///   mod can write a text above each player from its tick. One mod gets one component of the
    ///   body in a session. If a second mod declares the same component, it does not get it. The
    ///   log gives the two mods at the start.
    ///
    /// The acts of a player on a mod:
    ///
    /// - A key push that a hook of the client half of this mod got, when that half sent a request
    ///   to this mod. After it, the mod can only play an animation and show a model on the body.
    /// - A use of an entity of this mod. After it, the mod can do each write on the body.
    /// - A touch of a collider of this mod. After it, the mod can do each write on the body.
    ///
    /// Each function of the mod can write in that time, also its tick. The time stops a short time
    /// after the act. It stops immediately when a different player gets the control of the body.
    /// The start or the end of a connection, a tick and a signal are not acts of a player.
    ///
    /// The configuration of the server can stop the writes of one mod on each body that the mod
    /// did not make.
    ///
    /// In other conditions, a mod writes on the entity of a different mod only with a line in
    /// `[grants]` of the server configuration. That line gives `write` for the mod that
    /// made the entity. It does not apply to the body of a player. It lets the mod write only a
    /// component that the entity has. Thus a write of `label` on an entity with no label gives
    /// an error. No mod can write on an entity that no mod made, for example an entity of the map.
    ///
    /// # The component `label` keeps the mod that wrote it
    ///
    /// While `label` has a value that is not its start value, only the mod that wrote it can
    /// change it. Each mod with the rule above can write the start value of each field of
    /// `label`. Then the next mod can write it.
    ///
    /// # Errors
    ///
    /// - [`Refused`](crate::ErrorKind::Refused): the rule above does not let the mod write. The
    ///   message tells the mod, the mod that made the entity, and the change that is necessary.
    /// - [`Gone`](crate::ErrorKind::Gone): the entity is not in the world.
    /// - [`Unavailable`](crate::ErrorKind::Unavailable): the entity is a part, and its model
    ///   changes at this time.
    /// - [`NotDeclared`](crate::ErrorKind::NotDeclared): no enabled mod declares the component in
    ///   this session.
    /// - [`Other`](crate::ErrorKind::Other): the engine does not accept a value. For example, a
    ///   number that is `NaN`, or a text that is not correct (refer to [`Value`]).
    pub fn set_component<C: DeclaredComponent>(
        self,
        component: C,
    ) -> C::Write<impl HostOperation<WriteInput<C::Fields>, Output = Result<()>>> {
        let _ = component;
        C::write(self, write_component::<C::Fields>)
    }

    /// Reads all fields of one component of this entity, in one host operation.
    ///
    /// `component` is a component as an item: `component::Fall` from `declares!`, or
    /// [`engine::Transform`](crate::engine::Transform) and the other components of the engine. The two halves can
    /// read each entity, with no rule. A component of a mod gives its start values on an entity
    /// that has no different values.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // `engine` comes from the `prelude`. A crane reads the position and the turn of its hook
    /// // in one host operation.
    /// async fn hook_pose(hook: Entity) -> Result<(Vec3, Quat)> {
    ///     let transform = hook.get_component(engine::Transform).await?;
    ///     Ok((transform.translation, transform.rotation))
    /// }
    /// ```
    ///
    /// [`field`](Entity::field) reads one field. For a component of a different mod that the code
    /// knows only by its numbers, use [`get_component_by_id`](Entity::get_component_by_id).
    ///
    /// # Errors
    ///
    /// - [`Gone`](crate::ErrorKind::Gone): the entity is not in the world.
    /// - [`Unavailable`](crate::ErrorKind::Unavailable): the entity is a part, and its model
    ///   changes at this time.
    /// - [`NotDeclared`](crate::ErrorKind::NotDeclared): no enabled mod declares the component in
    ///   this session.
    /// - [`Other`](crate::ErrorKind::Other): the entity does not have the component. For `label`
    ///   before its first write, the message tells that.
    pub async fn get_component<C: DeclaredComponent>(self, component: C) -> Result<C::Fields> {
        let _ = component;
        let ids = C::Fields::field_ids()?;
        let read =
            crate::host::entity::get_component(self, C::Fields::component()?, ids.iter().copied())
                .await?;
        fields_from::<C::Fields>(&mut read.into_iter().map(|field| field.value))
    }
}

#[doc(hidden)]
pub struct WriteInput<F: ComponentFields> {
    pub entity: Entity,
    pub values: F::Values,
}

async fn write_component<F: ComponentFields>(input: WriteInput<F>) -> Result<()> {
    let component = F::component()?;
    let ids = F::field_ids()?;
    let fields = ids.iter().zip(input.values).filter_map(|(id, value)| {
        value.map(|value| Field {
            field: FieldId(*id),
            value,
        })
    });
    crate::host::entity::set_component(input.entity, component, fields).await
}

#[cfg(test)]
mod tests {
    use core::future::IntoFuture;
    use std::cell::RefCell;

    use super::*;
    use crate::counted_alloc::{record_then_answer, run_counted};
    use crate::engine::{self, transform};
    use crate::math::{Quat, Vec3};
    use crate::server::Value;

    type Input = WriteInput<transform::Fields>;

    fn sent<Op>(write: transform::Write<Op>) -> Option<Input> {
        let slot = RefCell::new(None);
        let write = transform::Write {
            entity: write.entity,
            values: write.values,
            operation: |input: Input| record_then_answer(&slot, input, 7),
        };
        run_counted(|| write.into_future());
        slot.take()
    }

    #[test]
    fn a_component_write_gives_each_set_field_to_the_host_function_in_its_place() {
        let moved = Vec3::new(1.0, 2.0, 3.0);
        let turned = Quat {
            x: 0.0,
            y: 0.6,
            z: 0.0,
            w: 0.8,
        };
        let grown = Vec3::new(4.0, 5.0, 6.0);
        let write = || Entity::new(1).set_component(engine::Transform);
        let cases = [
            (sent(write()), [None, None, None]),
            (
                sent(write().translation(moved).rotation(turned).scale(grown)),
                [
                    Some(Value::Vec3(moved)),
                    Some(Value::Quat(turned)),
                    Some(Value::Vec3(grown)),
                ],
            ),
        ];
        for (input, values) in cases {
            let Some(input) = input else {
                panic!("the host function got no input");
            };
            assert!(input.entity == Entity::new(1));
            assert_eq!(input.values.into_iter().collect::<Vec<_>>(), values);
        }
    }
}
