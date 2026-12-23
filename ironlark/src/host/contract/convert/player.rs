use crate::bindings::server::ironlark::host::session;
use crate::ids::SessionId;
use crate::shared::user::User;

/// The `Player` of a half, made by `make` from the record of the host. It moves the name.
pub(crate) fn player<P>(
    record: session::Player,
    make: impl FnOnce(SessionId, String, Option<User>) -> P,
) -> P {
    make(
        SessionId::new(record.session_id),
        record.name,
        record.user.map(|user| User { id: user.id.into() }),
    )
}
