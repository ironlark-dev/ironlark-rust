//! The components that a mod declares in its manifest, and their fields.
//!
//! A `[[declares.component]]` block gives a set of fields that an entity can hold. Each field has
//! a start value. From this block, `declares!` makes one name for the component, such as
//! `component::Fall`, and one name for each field, such as `fall::DropHeight`. The name of a field
//! has the type of its value. A number field reads and writes an `f32`, and a text field reads and
//! writes a `String`. Thus a value of an incorrect type causes a compile error.
//!
//! ```toml
//! [[declares.component]]
//! id = "fall"
//! fields = [
//!   { id = "drop-height", value = 1.5 },
//! ]
//!
//! [[declares.archetype]]
//! id = "cat"
//! model = "cat"
//! start-values = [
//!   { component = "fall", field = "drop-height", value = 3.0 },
//! ]
//! ```
//!
//! [`Entity::field`] reads one field of one entity. [`Entity::set_field`] writes one field.
//! [`Entity::set_component`] writes many fields, and [`Entity::get_component`] reads all fields,
//! each in one host operation. A read by state with
//! [`InStatesRead::with`](crate::entity_states::InStatesRead::with) gives the fields of one
//! component in each row. The components of the engine, in [`engine`](crate::engine), have the
//! same functions.
//!
//! An entity that has no start value from its body type reads the declared values. The engine
//! sends each write to all players, and a player who connects subsequently also gets it. The
//! engine does not send start values. Each peer reads them from the same manifests.

use core::marker::PhantomData;
use std::rc::Rc;

use crate::Entity;
use crate::error::{Error, Result};
use crate::ids::{ComponentId, FieldId};
use crate::math::{Quat, Rgba, Vec3};
use crate::server::entity::{Field, Value};

/// A field of a declared component, as `declares!` makes it. `F` is the set of fields of the
/// component, and `V` is the type of the value of the field.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `declares!` makes `fall::DropHeight` from the field `drop-height` of the
/// // block `[[declares.component]]` with `id = "fall"`.
/// use protocol::fall;
///
/// // Makes the drop height of this body half as large, for the server and all clients.
/// async fn tire(body: Entity) -> Result<()> {
///     let height = body.field(fall::DropHeight).await?;
///     body.set_field(fall::DropHeight, height * 0.5).await
/// }
/// ```
pub struct DeclaredField<F, V> {
    name: &'static str,
    id: fn() -> Result<FieldId>,
    read: fn(&F) -> V,
    write: fn(&mut F, V),
    of: PhantomData<fn(F) -> V>,
}

impl<F, V> Clone for DeclaredField<F, V> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<F, V> Copy for DeclaredField<F, V> {}

impl<F, V> DeclaredField<F, V> {
    /// The field `name`. Only `declares!` uses this function.
    #[doc(hidden)]
    pub const fn declared(
        name: &'static str,
        id: fn() -> Result<FieldId>,
        read: fn(&F) -> V,
        write: fn(&mut F, V),
    ) -> Self {
        Self {
            name,
            id,
            read,
            write,
            of: PhantomData,
        }
    }

    /// The name of the field as the host knows it. A field of a mod has its name in the
    /// manifest. A field of [`engine`](crate::engine) has its name with `_`.
    ///
    /// ```
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// assert_eq!(protocol::fall::DropHeight.name(), "drop-height");
    /// ```
    pub fn name(self) -> &'static str {
        self.name
    }

    /// The number of the field in this session, for [`Entity::get_component_by_id`] and
    /// [`Entity::set_component_by_id`]. The SDK gets the number one time and keeps it. A mod that
    /// has the component as an item uses [`Entity::set_component`] and
    /// [`Entity::get_component`], with no number.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// use protocol::fall;
    ///
    /// // A quiz keeps the numbers of the fields that it gives to a different mod.
    /// fn numbers() -> Result<[FieldId; 2]> {
    ///     Ok([fall::DropHeight.id()?, fall::RollHeight.id()?])
    /// }
    /// ```
    ///
    /// # What refuses
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) when no enabled mod declares the
    /// component or the field in this session.
    pub fn id(self) -> Result<FieldId> {
        (self.id)()
    }

    pub(crate) fn read(self, fields: &F) -> V {
        (self.read)(fields)
    }
}

/// All the fields of one declared component, as one value. A row of [`InStatesRead::with`](crate::entity_states::InStatesRead::with)
/// contains it. `declares!` makes it as `fall::Fields`. `Default` gives the declared values.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// use protocol::fall;
///
/// // The fields for a test of a body with a different drop height.
/// fn of_a_cat() -> fall::Fields {
///     fall::Fields::default().with(fall::DropHeight, 3.0)
/// }
/// ```
pub trait ComponentFields: Sized + Clone + Default {
    /// These fields with `field` set to `value`.
    fn with<V>(mut self, field: DeclaredField<Self, V>, value: V) -> Self {
        (field.write)(&mut self, value);
        self
    }

    /// The number of the component in this session. Only `declares!` writes this function.
    #[doc(hidden)]
    fn component() -> Result<ComponentId>;

    /// The number of each field, in the sequence of the manifest. The SDK makes the list one time.
    #[doc(hidden)]
    fn field_ids() -> Result<Rc<[u32]>>;

    /// The fields from one value each, in the sequence of the manifest. `None` for a value of a
    /// different type.
    #[doc(hidden)]
    fn from_values(values: &mut dyn Iterator<Item = Value>) -> Option<Self>;

    /// One value or `None` for each field, in the sequence of the manifest. Only `declares!` writes
    /// this type.
    #[doc(hidden)]
    type Values: IntoIterator<Item = Option<Value>>;
}

/// No fields. The rows of a read that gets no fields contain this.
impl ComponentFields for () {
    fn component() -> Result<ComponentId> {
        Err(Error::new(
            0,
            "a read with no fields names no component".to_string(),
            Vec::new(),
        ))
    }

    fn field_ids() -> Result<Rc<[u32]>> {
        Self::component().map(|_| Rc::from([]))
    }

    fn from_values(_values: &mut dyn Iterator<Item = Value>) -> Option<Self> {
        Some(())
    }

    type Values = [Option<Value>; 0];
}

/// A component as an item: `component::Fall` from `declares!`, or
/// [`engine::Transform`](crate::engine::Transform) and the other components of the engine.
///
/// - [`Entity::set_component`] writes its fields in one host operation.
/// - [`Entity::get_component`] reads all its fields in one host operation.
/// - [`InStatesRead::with`](crate::entity_states::InStatesRead::with) and
///   [`StateRowRead::with`](crate::entity_states::StateRowRead::with) give its fields in each row
///   of a read by state.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // In your mod, `declares!` makes `component::Fall` and `fall` from the block
/// // `[[declares.component]]` with `id = "fall"` in `mod.toml`.
/// use protocol::{component, fall};
///
/// // A lift sets two fields of its cabin in one host operation.
/// async fn reset(cabin: Entity) -> Result<()> {
///     cabin
///         .set_component(component::Fall)
///         .drop_height(1.5)
///         .roll_height(0.5)
///         .await
/// }
///
/// // It reads all fields of the component in one host operation.
/// async fn heights(cabin: Entity) -> Result<fall::Fields> {
///     cabin.get_component(component::Fall).await
/// }
/// ```
pub trait DeclaredComponent: Copy {
    /// All its fields as one value.
    type Fields: ComponentFields;

    /// The write that [`Entity::set_component`] gives, with one method for each field.
    type Write<Op>;

    /// A write on `entity` with no field in it. Only `declares!` writes this function.
    #[doc(hidden)]
    fn write<Op>(entity: Entity, operation: Op) -> Self::Write<Op>;

    /// The number of the component in this session, for [`Entity::get_component_by_id`] and
    /// [`Entity::set_component_by_id`]. The SDK gets the number one time and keeps it.
    ///
    /// # What refuses
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) when no enabled mod declares it in
    /// this session.
    fn id(self) -> Result<ComponentId> {
        Self::Fields::component()
    }
}

/// The type of the value of a declared field: `f32`, `bool`, `String`, [`Vec3`], [`Quat`] or
/// [`Rgba`].
///
/// Only these six types are field types. `declares!`
/// gives each field the type that its value in the manifest shows.
///
/// ```
/// use ironlark::FieldType;
///
/// fn doubled<V: FieldType + core::ops::Mul<f32, Output = V>>(value: V) -> V {
///     value * 2.0
/// }
/// assert_eq!(doubled(1.5_f32), 3.0);
/// ```
pub trait FieldType: Sized + sealed::Sealed {
    #[doc(hidden)]
    fn from_value(value: Value) -> Option<Self>;
    #[doc(hidden)]
    fn into_value(self) -> Value;
}

mod sealed {
    pub trait Sealed {}
}

macro_rules! field_type {
    ($type:ty, $variant:ident) => {
        impl sealed::Sealed for $type {}
        impl FieldType for $type {
            fn from_value(value: Value) -> Option<Self> {
                match value {
                    Value::$variant(held) => Some(held),
                    _ => None,
                }
            }
            fn into_value(self) -> Value {
                Value::$variant(self)
            }
        }
    };
}

field_type!(f32, Number);
field_type!(bool, Boolean);
field_type!(String, Text);
field_type!(Vec3, Vec3);
field_type!(Quat, Quat);
field_type!(Rgba, Rgba);

/// The number of the component `name`, kept in `cell`. Only `declares!` uses this function.
#[doc(hidden)]
pub fn resolve_component_once(
    cell: &crate::State<Option<ComponentId>>,
    name: &'static str,
) -> Result<ComponentId> {
    crate::protocol::resolved::resolve_once(cell, || crate::shared::resolve::component(name))
}

/// The number of the field `name` of the component `F`, kept in `cell`. Only `declares!` uses
/// this function.
#[doc(hidden)]
pub fn resolve_field_once<F: ComponentFields>(
    cell: &crate::State<Option<FieldId>>,
    name: &'static str,
) -> Result<FieldId> {
    crate::protocol::resolved::resolve_once(cell, || {
        crate::shared::resolve::field(F::component()?, name)
    })
}

/// The fields of `F` from the values of one row.
pub(crate) fn fields_from<F: ComponentFields>(
    values: &mut dyn Iterator<Item = Value>,
) -> Result<F> {
    F::from_values(values).ok_or_else(|| {
        Error::new(
            0,
            "the host answered fields that this mod does not declare as it answered them"
                .to_string(),
            Vec::new(),
        )
    })
}

/// The number of each field of `ids`, kept in `cell`. Only `declares!`
/// uses this function.
#[doc(hidden)]
pub fn field_ids_once(
    cell: &crate::State<Option<Rc<[u32]>>>,
    ids: &[fn() -> Result<FieldId>],
) -> Result<Rc<[u32]>> {
    if let Some(held) = cell.with_borrow_mut(|held| held.clone()) {
        return Ok(held);
    }
    let read: Rc<[u32]> = ids
        .iter()
        .map(|id| id().map(FieldId::number))
        .collect::<Result<_>>()?;
    cell.set(Some(Rc::clone(&read)));
    Ok(read)
}

impl Entity {
    /// One field of a declared component on this entity. The value is the value of the entity.
    /// If the entity has no value, it is the start value of its body type or the declared value.
    /// The server half and the client half can read it. Thus the client half can read the body
    /// that its player controls.
    ///
    /// ```
    /// use ironlark::client::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// use protocol::fall;
    ///
    /// async fn own_drop_height() -> Result<Option<f32>> {
    ///     let Some(me) = session::local_player() else {
    ///         return Ok(None);
    ///     };
    ///     let Some(body) = me.body().await? else {
    ///         return Ok(None);
    ///     };
    ///     body.field(fall::DropHeight).await.map(Some)
    /// }
    /// ```
    ///
    /// # What refuses
    ///
    /// [`Gone`](crate::ErrorKind::Gone) for an entity that is not in the world.
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) for a component that no enabled mod
    /// declares in this session.
    pub async fn field<F: ComponentFields, V: FieldType>(
        self,
        field: DeclaredField<F, V>,
    ) -> Result<V> {
        let read =
            crate::host::entity::get_component(self, F::component()?, [field.id()?.number()])
                .await?;
        read.into_iter()
            .next()
            .and_then(|read| V::from_value(read.value))
            .ok_or_else(|| {
                Error::new(
                    0,
                    format!(
                        "the host answered field '{}' with a value of another type",
                        field.name
                    ),
                    Vec::new(),
                )
            })
    }

    /// Writes one field of a component on this entity, in one host operation. It gives the same
    /// result as [`Entity::set_component`] with one field. The engine sends the write to all
    /// players, and a player who connects subsequently also gets it. A write of the same value
    /// sends no message. Only the server half can write, with the rule of
    /// [`Entity::set_component`].
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    /// use protocol::fall;
    ///
    /// // A lamp falls from a larger height before it breaks.
    /// async fn harden(lamp: Entity) -> Result<()> {
    ///     lamp.set_field(fall::DropHeight, 6.0).await?;
    ///     // The same write for a field of the engine.
    ///     lamp.set_field(engine::transform::Scale, Vec3::new(2.0, 2.0, 2.0)).await
    /// }
    /// ```
    ///
    /// # What refuses
    ///
    /// The errors of [`Entity::set_component`].
    pub async fn set_field<F: ComponentFields, V: FieldType>(
        self,
        field: DeclaredField<F, V>,
        value: V,
    ) -> Result<()> {
        let write = Field {
            field: field.id()?,
            value: value.into_value(),
        };
        crate::host::entity::set_component(self, F::component()?, [write]).await
    }
}
