use core::fmt;
use core::ops::RangeInclusive;

#[cfg(doc)]
use super::{Error, ErrorKind, Result};

/// An answer, and the answer is no.
///
/// A handler registered with
/// [`respond`](crate::protocol::RequestSpec::respond) on the request type
/// returns `Result<Resp, Refusal>`, and both arms travel. The response and the refusal
/// go back to the client half that waits for the reply of the method
/// [`send`](crate::client::SendRequest::send) of the request. Only here an author makes an
/// error and does not only get one, because a half waits for the reply.
///
/// # Not the same thing as an [`Error`]
///
/// An [`Error`] is a verb that did not happen. The mod asked the world for
/// something and the world declined. A `Refusal` is a reply the mod composed
/// on purpose, and refusing is a normal outcome of answering rather than a
/// fault.
///
/// The two come to the client half.
/// [`SendRequest::send`](crate::client::SendRequest::send) gives
/// `Result<Resp, Error>`, so a handler's refusal arrives on the client half as
/// an [`Error`] of kind [`ErrorKind::Refused`], carrying this value's
/// `Display` text as its message. The caller never sees the variant.
///
/// # Refuse with numbers
///
/// The variants exist so a refusal says what the caller has to change, and the
/// constructors exist so the numbers cannot drift from the check that produced
/// them. [`out_of_range`](Refusal::out_of_range) takes the range itself.
///
/// The example refuses a request to set a volume. `Refusal` and
/// [`Result`] both live at the crate root, and a handler that returns one
/// names the pair directly rather than through a prelude.
///
/// ```
/// // The two types come from the top of the SDK, and they are not for the server or the client only.
/// use ironlark::{Refusal, Result};
///
/// // `Set` is the type that a request function gives when it accepts the request.
/// struct Set { volume: i64 }
///
/// fn set_volume(asked: i64) -> Result<Set, Refusal> {
///     let accepted = 0..=100;
///     if !accepted.contains(&asked) {
///         // The check and the error use the same range.
///         return Err(Refusal::out_of_range("volume", accepted));
///     }
///     Ok(Set { volume: asked })
/// }
///
/// assert!(set_volume(30).is_ok());
/// // The mod that sent the request gets the `Display` text. Thus the sentence contains the limits.
/// assert_eq!(
///     set_volume(400).err().map(|no| no.to_string()).as_deref(),
///     Some("volume is out of range 0..=100"),
/// );
/// ```
///
/// # A refused verb in a request handler
///
/// A handler that acts on the world meets an [`Error`] when the world says no.
/// It matches the result where the verb was called and refuses the request in
/// its own words, with the host's sentence after them so the caller reads why.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is `ironlark::declares!("../mod.toml")` for a manifest with the
/// // block `[[declares.animation]] id = "swing"`.
/// async fn swing_the_asker(caller: Player) -> Result<(), Refusal> {
///     let body = match caller.body().await {
///         Ok(Some(body)) => body,
///         Ok(None) => {
///             return Err(Refusal::Unknown {
///                 message: "no body to swing".to_string(),
///             });
///         }
///         Err(e) => {
///             return Err(Refusal::Unknown {
///                 message: format!("no body to swing: {e}"),
///             });
///         }
///     };
///     match body.play_animation(protocol::animation::Swing, AtEnd::Finish).await {
///         Ok(_swing) => Ok(()),
///         Err(e) => Err(Refusal::Unknown {
///             message: format!("the swing did not play: {e}"),
///         }),
///     }
/// }
/// ```
///
/// [`Unknown`](Refusal::Unknown) has only a sentence. Use it when the cause
/// has no numbers. An example is a rule of the gamemode.
/// Do not use it when the cause has numbers, because the other mod cannot
/// read numbers from a sentence.
///
/// # The text that the other mod gets
///
/// The mod that sent the request gets only the text from the `Display`
/// of this value. The host adds the name of the mod and of the request.
/// The other mod does not get the fields. Thus the `Display` of each refusal
/// puts the name of the field and the two limits in the text.
///
/// The list of refusals is `#[non_exhaustive]`. Thus a `match` on it
/// must have a `_` arm.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    /// A field fell outside the range the handler accepts. Build it with
    /// [`out_of_range`](Refusal::out_of_range), which reads both bounds off
    /// the range the check used.
    OutOfRange {
        /// Which field.
        field: &'static str,
        /// The lowest value accepted.
        min: i64,
        /// The highest value accepted.
        max: i64,
    },
    /// The caller wears no persona, and this answer needs one. See
    /// [`no_profile`](Refusal::no_profile) for what a session answers.
    NoProfile,
    /// The request is longer than the maximum of the mod. The maximum of the
    /// host is [`ErrorKind::TooLarge`](ErrorKind::TooLarge), a different error.
    TooLarge {
        /// The maximum length that the mod accepts, in `u8` items.
        max: usize,
        /// The length of the request, in `u8` items.
        size: usize,
    },
    /// A reason the vocabulary above does not name. The sentence is the whole
    /// answer, so it is right only when the reason has no numbers in it.
    Unknown {
        /// What to tell the caller.
        message: String,
    },
}

impl Refusal {
    /// Builds an [`OutOfRange`](Refusal::OutOfRange) from the range the check
    /// itself used, so the bounds a caller is told cannot drift from the
    /// bounds that rejected it. `field` names what to change and rides into
    /// the `Display` sentence the caller reads.
    pub fn out_of_range(field: &'static str, range: RangeInclusive<i64>) -> Self {
        Refusal::OutOfRange {
            field,
            min: *range.start(),
            max: *range.end(),
        }
    }

    /// Builds a [`NoProfile`](Refusal::NoProfile), for a handler whose answer
    /// needs the persona the caller is playing.
    ///
    /// [`Player::profile`](crate::server::Player::profile) gives `None` for
    /// each player in a session. Thus a function that must have a `profile` gives
    /// this refusal for each request. Use it only where the reply has no
    /// meaning without a `profile`.
    pub fn no_profile() -> Self {
        Refusal::NoProfile
    }

    /// Makes a [`TooLarge`](Refusal::TooLarge) with the maximum of the mod and
    /// the length of the request. The message gives the two numbers.
    pub fn too_large(max: usize, size: usize) -> Self {
        Refusal::TooLarge { max, size }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::OutOfRange { field, min, max } => {
                write!(f, "{field} is out of range {min}..={max}")
            }
            Refusal::NoProfile => write!(f, "the caller plays no profile"),
            Refusal::TooLarge { max, size } => {
                write!(
                    f,
                    "payload of {size} bytes is more than the maximum of {max}"
                )
            }
            Refusal::Unknown { message } => f.write_str(message),
        }
    }
}

impl core::error::Error for Refusal {}
