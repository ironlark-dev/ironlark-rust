//! The typed shape an author hook is handed with a key edge.

/// Which side of a key press crossed the boundary.
///
/// It is the second argument of an author hook: a function of the mod's own that
/// the player's input reaches. A press has exactly one end: the player lets go,
/// [`Released`](InputEdge::Released), or the host ends the hold,
/// [`Interrupted`](InputEdge::Interrupted). Most handlers want the press alone.
/// A mod whose key asks its server half a question returns on anything else, so
/// holding the key is one round trip rather than two.
///
/// Client realm, and client only. Input happens on the machine a person is
/// sitting at. A server half declaring a hook with default bindings is refused
/// when the session starts, and what a server half learns about a press is
/// the data that its client half sends to it in a request
/// ([`SendRequest`](crate::client::SendRequest)).
///
/// The tick an edge belongs to is
/// [`Context::raised_at`](crate::Context::raised_at), the same clock every
/// other event is stamped against. A handler receives this, so there is nothing
/// here to refuse.
///
/// # Where an author hook comes from
///
/// The mod names it: `mod.toml` declares it as a record of `input-hooks` under
/// `[declares.client]`, the function being its id with `_` for `-`, and the
/// [`hooks!`](crate::client::hooks) line names the function. The SDK makes the
/// code that starts it. A manifest with one input hook:
///
/// ```toml
/// [declares.client]
/// input-hooks = [
///   { id = "use-door", default-bindings = ["key:f5", "pad:north"] },
/// ]
/// ```
///
/// `default-bindings` is the list of physical controls the mod suggests, one per
/// device, and the player rebinds whatever they like. No list is a hook waiting
/// to be bound. Which control fired never reaches the mod: the handler is entered
/// with the edge, and a keycode is the host's business.
///
/// A name in the [`hooks!`](crate::client::hooks) line that the manifest does
/// not declare is a compile error. A declaration that the line does not name
/// gets no code, and the mod does not get its edges.
///
/// ```
/// use ironlark::client::prelude::*;
///
/// // The `prelude` import above gives `Context` and `InputEdge`.
/// // `use_door` is not a hook of the contract. It is a hook of this mod, and the
/// // manifest declares it with that name.
/// # ironlark::client::hooks!("doctest/mod.toml"; use_door);
/// # /*
/// ironlark::client::hooks!(use_door);
/// # */
///
/// async fn use_door(_ctx: Context, edge: InputEdge) {
///     if edge != InputEdge::Pressed {
///         return;
///     }
///     log::debug!("the door key went down");
/// }
/// ```
///
/// # Holding a key
///
/// A mod that acts for as long as the key is down starts on the press and stops
/// on either end. A door held open while the key is down slams when the player
/// lets go, [`Released`](InputEdge::Released), and swings shut quietly on
/// [`Interrupted`](InputEdge::Interrupted), which the player did not choose.
///
/// ```
/// use ironlark::client::prelude::*;
///
/// # ironlark::client::hooks!("doctest/mod.toml"; use_door);
/// # /*
/// ironlark::client::hooks!(use_door);
/// # */
///
/// async fn use_door(_ctx: Context, edge: InputEdge) {
///     match edge {
///         InputEdge::Pressed => log::debug!("the door is held open"),
///         InputEdge::Released => log::debug!("the door slams"),
///         InputEdge::Interrupted => log::debug!("the door swings shut"),
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEdge {
    /// The key went down.
    Pressed,
    /// The player let the key up.
    Released,
    /// The host ended the hold, and the player did not let go: a menu opened, or
    /// the window lost focus. Nothing more arrives for that press.
    Interrupted,
}
