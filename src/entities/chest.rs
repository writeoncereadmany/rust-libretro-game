use crate::component::graphics::Sprite;
use crate::component::lifecycle::Destroy;
use crate::component::physics::{Acceleration, Gravity, Position, Velocity};
use crate::entities::key::Unlock;
use derive::{Constant, Event, system, spawn};
use engine::entities::entity::{entity, Entities, EntityId, Id};
use engine::events::event::Events;
use engine::events::spawner::Spawn;
use engine::shapes::shape::Shape;
use crate::component::collisions::{Actor, Collided, Interactable};
use crate::entities::hero::Hero;
use crate::entities::sparkle::SpawnSparkle;
use crate::game::game::{IncreaseMultiplier, Score};

#[derive(Event)]
pub struct SpawnChest(f64, f64);

#[derive(Event)]
pub struct SpawnOpenChest(f64, f64);

#[derive(Event)]
pub struct SpawnRuby(f64, f64);

#[derive(Event)]
pub struct PickupRuby(EntityId);

#[derive(Constant, Clone)]
pub struct Chest();

#[derive(Constant, Clone)]
pub struct Ruby();

#[spawn("Chest")]
fn chest(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnChest(spawn.x, spawn.y));
}

#[spawn("Ruby")]
fn ruby(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnRuby(spawn.x, spawn.y));
}

#[system]
pub fn spawn_chest(&SpawnChest(x, y): &SpawnChest, world: &mut Entities, _events: &mut Events) {
    world.spawn(entity()
        .with(Chest())
        .with(Sprite::sprite("chest_closed", 3))
        .with(Position(x, y))
    );
}

#[system]
pub fn spawn_open_chest(&SpawnOpenChest(x, y): &SpawnOpenChest, world: &mut Entities, _events: &mut Events) {
    world.spawn(entity()
        .with(Sprite::sprite("chest_open", 3))
        .with(Position(x, y))
    );
}

#[system]
pub fn spawn_ruby(&SpawnRuby(x, y): &SpawnRuby, world: &mut Entities, _events: &mut Events) {
    world.spawn(entity()
        .with(Ruby())
        .with(Sprite::sprite("ruby", 5))
        .with(Position(x, y))
        .with(Velocity(0.0, 300.0))
        .with(Acceleration(0.0, 0.0))
        .with(Shape::bbox(0.0, 0.0, 12.0, 12.0))
        .with(Gravity())
        .with(Actor())
        .with(Interactable())
    );
}

#[system]
pub fn unlock(_: &Unlock, world: &mut Entities, events: &mut Events) {
    world.apply(|(Chest(), Position(x, y), Id(id)) | {
        events.fire(Destroy(id));
        events.fire(SpawnOpenChest(x, y));
        events.fire(SpawnRuby(x, y));
    });
}

#[system]
fn pickup_ruby(Collided(first, second, _): &Collided, world: &mut Entities, events: &mut Events) {
    world.apply_to_pair(first, second, |Ruby(), Hero()| events.fire(PickupRuby(*first)));
    world.apply_to_pair(second, first, |Ruby(), Hero()| events.fire(PickupRuby(*second)));
}

#[system]
fn collect_ruby(PickupRuby(ruby): &PickupRuby, world: &mut Entities, events: &mut Events) {
    if let Some(Position(x, y)) = world.delete(ruby) {
        events.fire(SpawnSparkle(x, y));
        events.fire(IncreaseMultiplier());
        events.fire(Score(100));
    }
}