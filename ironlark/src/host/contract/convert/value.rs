use crate::bindings::server::ironlark::host::entity_reads::ComponentField;
use crate::bindings::server::ironlark::host::types::FieldValue;
use crate::ids::FieldId;
use crate::server::entity::{Field, Value};

impl From<Value> for FieldValue {
    fn from(value: Value) -> Self {
        match value {
            Value::Number(n) => FieldValue::Number(n),
            Value::Boolean(b) => FieldValue::Boolean(b),
            Value::Text(t) => FieldValue::Text(t),
            Value::Vec3(v) => FieldValue::Vec3(v.into()),
            Value::Quat(q) => FieldValue::Quat(q.into()),
            Value::Rgba(c) => FieldValue::Rgba(c.into()),
        }
    }
}

impl From<FieldValue> for Value {
    fn from(value: FieldValue) -> Self {
        match value {
            FieldValue::Number(n) => Value::Number(n),
            FieldValue::Boolean(b) => Value::Boolean(b),
            FieldValue::Text(t) => Value::Text(t),
            FieldValue::Vec3(v) => Value::Vec3(v.into()),
            FieldValue::Quat(q) => Value::Quat(q.into()),
            FieldValue::Rgba(c) => Value::Rgba(c.into()),
        }
    }
}

impl From<Field> for ComponentField {
    fn from(field: Field) -> Self {
        ComponentField {
            field: field.field.number(),
            value: field.value.into(),
        }
    }
}

impl From<ComponentField> for Field {
    fn from(field: ComponentField) -> Self {
        Field {
            field: FieldId::new(field.field),
            value: field.value.into(),
        }
    }
}
