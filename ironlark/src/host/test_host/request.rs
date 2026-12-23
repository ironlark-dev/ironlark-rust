use crate::error::{Error, Result, code};
use crate::host::dispatch::dispatch_request;
use crate::ids::{RequestId, SessionId};
use crate::protocol::RequestSpec;
use crate::testing::{FakePlayer, configured_response, detached};

/// The bytes that a test set for the request. If the test set no bytes, the result of the server
/// half of this mod. Thus a test of the client half can use the server half of the same mod.
pub(crate) async fn request<R: RequestSpec>(id: RequestId, bytes: Vec<u8>) -> Result<Vec<u8>> {
    let name = R::NAME;
    crate::testing::request(name, &bytes)?;
    if let Some(stated) = configured_response(name) {
        return Ok(stated);
    }
    let caller = FakePlayer::new(SessionId::new(0), "Ada").into_player();
    dispatch_request(detached(), caller, id, bytes)
        .await
        .map_err(|refusal| Error::new(code::REFUSAL, refusal.to_string(), Vec::new()))
}
