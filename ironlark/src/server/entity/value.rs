#[cfg(doc)]
use super::Entity;
use crate::ids::FieldId;
use crate::math::Vec3;

/// One field of a component and its value, by the number of the field.
///
/// [`Entity::get_component_by_id`] gives one `Field` for each field number that it gets. The
/// field is a [`FieldId`] from [`resolve::field`](crate::server::resolve::field), and the value
/// is a [`Value`], one of six types. A mod that has the component as an item reads all its fields
/// with [`Entity::get_component`], and gets each field with its Rust type.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // A platform reads the weight on it from a component of a different mod. The mod
/// // found the two numbers with `resolve` in `init`.
/// async fn weight(platform: Entity, scale: ComponentId, weight: FieldId) -> Result<f32> {
///     let read = platform.get_component_by_id(scale, &[weight]).await?;
///     match read.into_iter().next().map(|field| field.value) {
///         Some(Value::Number(kilograms)) => Ok(kilograms),
///         _ => Ok(0.0),
///     }
/// }
/// ```
///
/// [`Entity::set_component_by_id`] writes fields by their numbers. It gets each value with its
/// Rust type, thus a write makes no `Field`.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// The number of the field.
    pub field: FieldId,
    /// The value of the field.
    pub value: Value,
}

/// The six types of value that a field of a component can have.
///
/// A mod cannot read or write a field of a different type by numbers.
///
/// A read by numbers gives each value in a [`Field`]
/// ([`Entity::get_component_by_id`](super::Entity::get_component_by_id)). A write by numbers
/// gets each value with its Rust type, and the SDK makes the `Value`
/// ([`Entity::set_component_by_id`](super::Entity::set_component_by_id)).
///
/// This type is `#[non_exhaustive]`. Thus a `match` on a value that a mod
/// reads must have a `_` arm. The host gives no other type of value. Thus
/// the `_` arm does not operate.
///
/// # What refuses
///
/// A write with one incorrect value changes no field.
///
/// - [`Number`](Value::Number), [`Vec3`](Value::Vec3), [`Quat`](Value::Quat)
///   and [`Rgba`](Value::Rgba) must be finite in every number they carry. One
///   NaN or infinity refuses the whole call.
/// - [`Text`](Value::Text) is capped at 256 **bytes**, not characters, so
///   sixty-four four-byte characters fit and sixty-five do not. No control
///   characters, newlines included. Non-empty text must put at least one
///   visible character on screen, which rules out whitespace-only and
///   zero-width-only strings, because an invisible value would squat a row
///   while displaying nothing. Text is refused whole and never truncated, since
///   a silently shortened line would replicate as something nobody wrote. The
///   empty string is legal and is the inert state.
/// - [`Boolean`](Value::Boolean) has nothing to refuse.
///
/// Also, the type of the value must be the type of the field.
///
/// # Example
///
/// A read of one text field by its number. The mod found the numbers of the component and of
/// the field with [`resolve::component`](crate::server::resolve::component) and
/// [`resolve::field`](crate::server::resolve::field), one time in `init`.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The mod gives the two numbers here. `Entity`, `Value` and the two number types come
/// // from the `prelude` above.
/// async fn read_the_sign(door: &Entity, board: ComponentId, text: FieldId) {
///     match door.get_component_by_id(board, &[text]).await {
///         Ok(fields) => match fields.into_iter().next().map(|f| f.value) {
///             Some(Value::Text(line)) => log::info!("the door reads {line}"),
///             Some(other) => log::warn!("the label line is not text: {other:?}"),
///             None => log::warn!("the label row answered with no field"),
///         },
///         Err(e) => log::warn!("the label is unreadable: {e}"),
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A scalar, a distance or a factor among them.
    Number(f32),
    /// A flag.
    Boolean(bool),
    /// One line of text, under the rules above.
    Text(String),
    /// A position or a direction, in metres where it is a position.
    Vec3(Vec3),
    /// An orientation.
    Quat(crate::math::Quat),
    /// A colour, sRGB with an alpha channel.
    Rgba(crate::math::Rgba),
}
