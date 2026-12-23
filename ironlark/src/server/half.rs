//! The trait that [`hooks!`](super::hooks) makes for a server half. Each hook has an empty body.

use super::entity::Entity;
use super::events::{ContactEdge, LeaveReason, PhysicsObject};
use super::player::Player;
use crate::context::Context;
use crate::math::Vec3;

#[doc(hidden)]
#[allow(async_fn_in_trait)]
pub trait ServerMod {
    async fn init() {}
    async fn on_join(_ctx: Context, _player: Player) {}
    async fn on_leave(_ctx: Context, _player: Player, _reason: LeaveReason) {}
    async fn on_tick(_ctx: Context, _dt: f32) {}
    async fn on_interact(
        _ctx: Context,
        _player: Player,
        _entity: Entity,
        _hit_point: Vec3,
        _distance: f32,
    ) {
    }
    async fn on_contact(
        _ctx: Context,
        _entity: Entity,
        _other: PhysicsObject,
        _point: Vec3,
        _edge: ContactEdge,
    ) {
    }
    async fn on_control_changed(
        _ctx: Context,
        _player: Player,
        _previous: Option<Entity>,
        _current: Option<Entity>,
    ) {
    }
}
