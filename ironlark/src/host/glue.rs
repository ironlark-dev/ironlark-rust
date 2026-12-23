use crate::bindings::client::exports::ironlark::host::client_api as capi;
use crate::bindings::server::exports::ironlark::host::server_api as sapi;
use crate::bindings::server::ironlark::host::player as host_player;
use crate::bindings::server::ironlark::host::session;
use crate::bindings::server::ironlark::host::types;
use crate::client::half::ClientMod;
use crate::client::input::InputEdge;
use crate::context::Context;
use crate::error::{Result, code};
use crate::host::{dispatch, log_bridge};
use crate::ids::{RequestId, SignalId, SourceId};
use crate::math::Vec3;
use crate::server::entity::Entity;
use crate::server::events::{ContactEdge, LeaveReason, PhysicsObject};
use crate::server::half::ServerMod;
use crate::server::player::Player;

/// The `Player` of a hook. Three reads of the resource, with no wait for the world.
fn player(resource: &host_player::Player) -> Player {
    let record = session::Player {
        session_id: resource.session(),
        name: resource.name(),
        user: resource.user().map(|id| session::User { id }),
    };
    super::calls::convert::player::player(record, Player::new)
}

impl<T: ServerMod> sapi::Guest for T {
    async fn init() {
        log_bridge::install();
        <T as ServerMod>::init().await;
    }

    async fn on_join(ctx: types::Context, p: &host_player::Player, arrival: sapi::Arrival) {
        let _ = arrival;
        <T as ServerMod>::on_join(Context::from(ctx), player(p)).await;
    }

    async fn on_leave(ctx: types::Context, p: &host_player::Player, reason: sapi::LeaveReason) {
        let reason = match reason {
            sapi::LeaveReason::Quit => LeaveReason::Quit,
            sapi::LeaveReason::Kicked => LeaveReason::Kicked,
            sapi::LeaveReason::Timeout => LeaveReason::Timeout,
        };
        <T as ServerMod>::on_leave(Context::from(ctx), player(p), reason).await;
    }

    async fn on_tick(ctx: types::Context, dt: f32) {
        <T as ServerMod>::on_tick(Context::from(ctx), dt).await;
    }

    async fn on_interact(
        ctx: types::Context,
        p: &host_player::Player,
        target: u64,
        hit: types::Vec3,
        distance: f32,
    ) {
        <T as ServerMod>::on_interact(
            Context::from(ctx),
            player(p),
            Entity::new(target),
            Vec3::from(hit),
            distance,
        )
        .await;
    }

    async fn on_contact(
        ctx: types::Context,
        target: u64,
        other: types::PhysicsObject,
        point: types::Vec3,
        edge: sapi::ContactEdge,
    ) {
        let edge = match edge {
            sapi::ContactEdge::Started => ContactEdge::Started,
            sapi::ContactEdge::Ended => ContactEdge::Ended,
        };
        <T as ServerMod>::on_contact(
            Context::from(ctx),
            Entity::new(target),
            PhysicsObject::from(other),
            Vec3::from(point),
            edge,
        )
        .await;
    }

    async fn on_request(
        ctx: types::Context,
        p: &host_player::Player,
        request: u32,
        payload: Vec<u8>,
    ) -> Result<Vec<u8>, types::Error> {
        dispatch::dispatch_request(
            Context::from(ctx),
            player(p),
            RequestId::new(request),
            payload,
        )
        .await
        .map_err(|refusal| types::Error {
            code: code::REFUSAL,
            message: refusal.to_string(),
            data: Vec::new(),
        })
    }

    async fn on_signal(ctx: types::Context, signal: u32, source: u32, payload: Vec<u8>) {
        dispatch::dispatch_signal(
            Context::from(ctx),
            SignalId::new(signal),
            SourceId::new(source),
            payload,
        )
        .await;
    }

    async fn on_control_changed(
        ctx: types::Context,
        p: &host_player::Player,
        previous: Option<u64>,
        current: Option<u64>,
    ) {
        <T as ServerMod>::on_control_changed(
            Context::from(ctx),
            player(p),
            previous.map(Entity::new),
            current.map(Entity::new),
        )
        .await;
    }

    async fn on_body_spawned(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_body_despawned(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_entity_spawned(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_entity_despawned(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_component_changed(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_map_loaded(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_map_unloaded(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_session_started(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_session_ended(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn on_profile_swapped(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
    async fn body_spawn_requested(_ctx: types::Context) -> sapi::Verdict {
        sapi::Verdict::Allow
    }
}

impl<T: ClientMod> capi::Guest for T {
    async fn init() {
        log_bridge::install();
        <T as ClientMod>::init().await;
    }

    async fn on_tick(ctx: types::Context, dt: f32) {
        <T as ClientMod>::on_tick(Context::from(ctx), dt).await;
    }

    async fn on_signal(ctx: types::Context, signal: u32, source: u32, payload: Vec<u8>) {
        dispatch::dispatch_signal(
            Context::from(ctx),
            SignalId::new(signal),
            SourceId::new(source),
            payload,
        )
        .await;
    }

    async fn on_input(ctx: types::Context, hook: u32, edge: capi::InputEdge) {
        let edge = match edge {
            capi::InputEdge::Pressed => InputEdge::Pressed,
            capi::InputEdge::Released => InputEdge::Released,
            capi::InputEdge::Interrupted => InputEdge::Interrupted,
        };
        <T as ClientMod>::on_input(Context::from(ctx), hook, edge).await;
    }
}
