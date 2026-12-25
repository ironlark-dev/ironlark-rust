//! [`Entity`] as the `ironlark.Entity` message of the platform. A field of that
//! type in a schema is an `Entity` in Rust.

use crate::Entity;
use prost::bytes::{Buf, BufMut};
use prost::encoding::{DecodeContext, WireType, skip_field, uint64};
use prost::{DecodeError, Message};

/// The tag of the number inside `ironlark.Entity`.
const NUMBER: u32 = 1;

/// An entity field missing from a message reads as 0, which no entity is, so a
/// verb naming it answers gone.
impl Default for Entity {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Message for Entity {
    fn encode_raw(&self, buf: &mut impl BufMut) {
        let number = u64::from(*self);
        if number != 0 {
            uint64::encode(NUMBER, &number, buf);
        }
    }

    fn merge_field(
        &mut self,
        tag: u32,
        wire_type: WireType,
        buf: &mut impl Buf,
        context: DecodeContext,
    ) -> Result<(), DecodeError> {
        if tag != NUMBER {
            return skip_field(wire_type, tag, buf, context);
        }
        let mut number = u64::from(*self);
        uint64::merge(wire_type, &mut number, buf, context)?;
        *self = Self::new(number);
        Ok(())
    }

    fn encoded_len(&self) -> usize {
        let number = u64::from(*self);
        if number == 0 {
            0
        } else {
            uint64::encoded_len(NUMBER, &number)
        }
    }

    fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use crate::Entity;
    use prost::Message;

    #[derive(Clone, PartialEq, prost::Message)]
    struct Pressed {
        #[prost(message, required, tag = "1")]
        target: Entity,
        #[prost(message, repeated, tag = "2")]
        near: Vec<Entity>,
    }

    #[derive(Clone, PartialEq, prost::Message)]
    struct PressedAsWritten {
        #[prost(message, optional, tag = "1")]
        target: Option<EntityAsWritten>,
    }

    #[derive(Clone, PartialEq, prost::Message)]
    struct EntityAsWritten {
        #[prost(uint64, tag = "1")]
        number: u64,
    }

    #[test]
    fn an_entity_field_travels_as_its_number() {
        let sent = Pressed {
            target: Entity::new(42),
            near: vec![Entity::new(7), Entity::new(9)],
        };
        let bytes = sent.encode_to_vec();
        let Ok(back) = Pressed::decode(&bytes[..]) else {
            panic!("what encode wrote has to decode");
        };
        assert_eq!(back, sent);

        let Ok(read) = PressedAsWritten::decode(&bytes[..]) else {
            panic!("any peer reads the schema's own shape");
        };
        assert_eq!(read.target, Some(EntityAsWritten { number: 42 }));
    }
}
