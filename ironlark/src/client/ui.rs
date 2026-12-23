//! The text that this player sees on the screen, above the world.
//!
//! The host shows one panel above the world. Each client half has one line in
//! it, and the key of the line is the mod that wrote it. Thus a mod writes its
//! line, and it cannot read or remove the line of a different mod.
//!
//! [`set_overlay_text`] is the full function. The host gives no other controls on the
//! screen, because the mods make them. A mod that must show more uses its
//! scenes, not an interface of the host.
//!
//! ```
//! // This line imports `Context`, `InputEdge` and `ui`.
//! use ironlark::client::prelude::*;
//!
//! // This mod has one line. When you write it again, the new text replaces it.
//! // When you write an empty text, the line is removed.
//! async fn pushed(_ctx: Context, edge: InputEdge) {
//!     match edge {
//!         InputEdge::Pressed => ui::set_overlay_text("the door opens"),
//!         InputEdge::Released | InputEdge::Interrupted => ui::set_overlay_text(""),
//!     }
//! }
//! ```

/// Writes the line of this mod on the screen of this machine.
///
/// The host keeps one line for each client half, and the key of the line is
/// the mod that wrote it. It shows the lines in one panel, in the sequence of
/// the mod names. A new text replaces only the line of the mod that writes it.
/// Thus two mods cannot remove the lines of each other, and the position of a
/// line does not change with the sequence of the writes. An empty text removes
/// the line of the mod. When the client half of the mod stops, its line goes
/// out of the panel too.
///
/// A mod writes its full line each time. No function adds text to a line or
/// changes a part of it. Thus a mod that shows a value writes the full text
/// again when the value changes.
///
/// The host keeps a maximum of 128 letters and removes the remaining letters.
/// It does not tell the mod. The panel has no styles, no position that a mod
/// selects, no second line and no area.
///
/// Only the client half has this function, because the screen is on one
/// machine. To tell a text to each player, a server mod sends a signal with
/// [`server::SendSignal::send`](crate::server::SendSignal::send), and each
/// client half writes its line from the signal.
///
/// It gives no result and no error. The host shows the text in its next
/// frame. Out of the engine the function does not operate and keeps no record.
/// Thus a test cannot read the text. Examine the value that the mod calculates
/// before the mod gives it to this function.
///
/// The example is the client half of a mod. `client::prelude` contains `ui`,
/// and the line has no declaration in `mod.toml`.
///
/// ```
/// // This line imports `ui`.
/// use ironlark::client::prelude::*;
///
/// ironlark::client::hooks!(init);
///
/// async fn init() {
///     // This changes only the line of this mod. The lines of other mods stay the same.
///     show(false);
/// }
///
/// fn show(open: bool) {
///     ui::set_overlay_text(if open { "door: open" } else { "door: closed" });
/// }
/// ```
pub fn set_overlay_text(text: &str) {
    crate::host::screen_text::set_overlay_text(text);
}
