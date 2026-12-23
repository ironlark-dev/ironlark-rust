use crate::bindings::client::ironlark::host::ui as host;

pub(crate) fn set_overlay_text(text: &str) {
    host::set_overlay_text(text);
}
