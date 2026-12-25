use crate::bindings::server::ironlark::host::types;
use crate::ids::SessionId;
use crate::server::entity::Entity;
use crate::server::events::PhysicsObject;

impl From<types::PhysicsObject> for PhysicsObject {
    fn from(object: types::PhysicsObject) -> Self {
        match object {
            types::PhysicsObject::Player(player_body) => PhysicsObject::Player {
                player: SessionId::new(player_body.player),
                body: Entity::new(player_body.body),
            },
            types::PhysicsObject::Entity(entity) => PhysicsObject::Entity(Entity::new(entity)),
            types::PhysicsObject::MapGeometry => PhysicsObject::MapGeometry,
        }
    }
}
