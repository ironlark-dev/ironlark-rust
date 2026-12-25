//! The data of a message: the two functions that write it and the two that read it.
//!
//! The encoding is protobuf, through [`prost`], and the SDK adds no framing of
//! its own. The envelope around a payload — the name, the raiser, the era of
//! the wire it travelled on — is the host's, so a version byte here would be a
//! second answer to a question already answered.

use crate::error::{Error, Refusal, Result};
use core::cell::Cell;
use prost::Message;

/// One allocation, sized exactly: prost asks the message its encoded length
/// and fills a buffer of that length, so nothing downstream re-copies.
pub(crate) fn encode<T: Message>(value: &T) -> Vec<u8> {
    value.encode_to_vec()
}

thread_local! {
    static KEPT: Cell<Vec<u8>> = const { Cell::new(Vec::new()) };
}

/// Writes `value` into the one `Vec` that the SDK keeps, and gives that data to `send`. Thus a
/// send in a tick gets no new space after the first send of that length.
pub(crate) fn send_encoded<T: Message, R>(
    value: &T,
    send: impl FnOnce(&[u8]) -> Result<R>,
) -> Result<R> {
    let mut buffer = KEPT.take();
    buffer.clear();
    let sent = match value.encode(&mut buffer) {
        Ok(()) => send(&buffer),
        Err(cause) => Err(Error::new(
            0,
            format!("the payload did not encode: {cause}"),
            Vec::new(),
        )),
    };
    KEPT.set(buffer);
    sent
}

pub(crate) fn decode<T: Message + Default>(bytes: &[u8]) -> Result<T> {
    T::decode(bytes).map_err(|cause| {
        Error::new(
            0,
            format!("payload does not parse as the declared type: {cause}"),
            Vec::new(),
        )
    })
}

/// The decode a request handler applies to what arrived. A stale peer becomes a
/// typed refusal the caller reads, never a silently wrong value.
pub(crate) fn decode_refusing<T: Message + Default>(bytes: &[u8]) -> Result<T, Refusal> {
    decode(bytes).map_err(|e| Refusal::Unknown {
        message: e.message().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::{decode, encode, send_encoded};

    #[derive(Clone, PartialEq, prost::Message)]
    struct Sample {
        #[prost(uint64, tag = "1")]
        who: u64,
        #[prost(uint32, tag = "2")]
        score: u32,
    }

    #[test]
    fn roundtrips_with_no_spare_capacity() {
        let value = Sample { who: 42, score: 9 };
        let bytes = encode(&value);
        assert_eq!(
            bytes.capacity(),
            bytes.len(),
            "spare capacity makes every crossing re-copy the payload"
        );
        let Ok(back) = decode::<Sample>(&bytes) else {
            panic!("what encode wrote has to decode");
        };
        assert_eq!(back, value);
    }

    #[test]
    fn a_second_send_uses_the_buffer_of_the_first_and_only_its_own_bytes() {
        let first = Sample { who: 42, score: 9 };
        let second = Sample { who: 7, score: 1 };
        let Ok(first_buffer) = send_encoded(&first, |bytes| Ok(bytes.as_ptr())) else {
            panic!("a sample encodes");
        };
        let sent = send_encoded(&second, |bytes| {
            Ok((bytes.as_ptr(), decode::<Sample>(bytes)))
        });
        let Ok((second_buffer, Ok(back))) = sent else {
            panic!("a sample encodes and decodes");
        };
        assert_eq!(second_buffer, first_buffer, "a send made a new buffer");
        assert_eq!(back, second, "a send gave bytes of an earlier send");
    }
}
