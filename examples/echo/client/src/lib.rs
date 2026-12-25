mod protocol {
    ironlark::declares!();
}

use ironlark::client::prelude::*;
use protocol::{AdvanceRequest, Value};

ironlark::client::hooks!(init, echo);

async fn init() {
    Value::observe(on_value);
}

/// The mod's own hook. `mod.toml` binds it to a key by default and the
/// player rebinds it.
async fn echo(_ctx: Context, edge: InputEdge) {
    if edge != InputEdge::Pressed {
        return;
    }
    match (AdvanceRequest { amount: 1 }).send().await {
        Ok(answer) => log::info!("the server answered {}", answer.value),
        Err(e) => log::error!("echo: the server did not answer: {e}"),
    }
}

async fn on_value(_ctx: Context, _from: SourceId, stated: Value) {
    log::info!("the value is now {}", stated.value);
}
