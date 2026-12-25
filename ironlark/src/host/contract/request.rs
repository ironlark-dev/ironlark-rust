use crate::bindings::client::ironlark::host::request as host;
use crate::error::Result;
use crate::ids::RequestId;
use crate::protocol::RequestSpec;

// The test host uses the type.
#[allow(clippy::extra_unused_type_parameters)]
pub(crate) async fn request<R: RequestSpec>(id: RequestId, bytes: Vec<u8>) -> Result<Vec<u8>> {
    let answer = host::request(id.number(), bytes).await?;
    Ok(answer)
}
