//! [`SessionId`] as the `ironlark.SessionId` message of the platform. A field of
//! that type in a schema is a `SessionId` in Rust, and goes as its number.

use crate::SessionId;
use prost::bytes::{Buf, BufMut};
use prost::encoding::{DecodeContext, WireType, skip_field, uint64};
use prost::{DecodeError, Message};

/// The tag of the number in `ironlark.SessionId`.
const NUMBER: u32 = 1;

/// A field that is not in a message gives 0. The session gives the number 0 to
/// no player, thus a read on that player gives `Gone`.
impl Default for SessionId {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Message for SessionId {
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
    use crate::SessionId;
    use prost::Message;

    #[derive(Clone, PartialEq, prost::Message)]
    struct Leader {
        #[prost(message, required, tag = "1")]
        player: SessionId,
    }

    #[derive(Clone, PartialEq, prost::Message)]
    struct LeaderAsWritten {
        #[prost(message, optional, tag = "1")]
        player: Option<SessionIdAsWritten>,
    }

    #[derive(Clone, PartialEq, prost::Message)]
    struct SessionIdAsWritten {
        #[prost(uint64, tag = "1")]
        number: u64,
    }

    #[test]
    fn a_session_field_goes_as_its_number() {
        let sent = Leader {
            player: SessionId::new(7),
        };
        let bytes = sent.encode_to_vec();
        let Ok(back) = Leader::decode(&bytes[..]) else {
            panic!("the encoded message decodes");
        };
        assert_eq!(back, sent);
        let Ok(read) = LeaderAsWritten::decode(&bytes[..]) else {
            panic!("each peer reads the shape of the schema");
        };
        assert_eq!(read.player, Some(SessionIdAsWritten { number: 7 }));
    }
}
