use crate::component::collisions::{Collided, Interactable};
use crate::component::graphics::{Animation, Sprite};
use crate::component::lifecycle::Destroy;
use crate::component::physics::Position;
use crate::component::time::{Period, Phase};
use crate::entities::hero::Hero;
use crate::game::game::{BuyDouble, BuyExtend, BuyMetamultiplier};
use derive::{spawn, system, Constant, Event, Variable};
use engine::entities::entity::{entity, Entities, EntityId};
use engine::events::event::Events;
use engine::events::spawner::Spawn;
use engine::shapes::shape::Shape;
use std::time::Duration;

#[derive(Constant, Clone, Copy)]
enum BalloonType {
    RedBalloon,
    BlueBalloon,
    GreenBalloon
}

#[derive(Constant, Clone)]
struct Balloon(BalloonType);

#[derive(Constant, Clone)]
struct BasePosition(f64, f64);

#[derive(Event)]
pub struct SpawnBalloon(f64, f64, BalloonType);

#[derive(Event)]
pub struct SpawnBalloonPop(f64, f64);

#[spawn("RedBalloon")]
fn red_balloon(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnBalloon(spawn.x, spawn.y, BalloonType::RedBalloon));
}

#[spawn("GreenBalloon")]
fn green_balloon(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnBalloon(spawn.x, spawn.y, BalloonType::GreenBalloon));
}

#[spawn("BlueBalloon")]
fn blue_balloon(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnBalloon(spawn.x, spawn.y, BalloonType::BlueBalloon));
}

#[system]
fn spawn_balloon(&SpawnBalloon(x, y, balloon_type): &SpawnBalloon, world: &mut Entities, _events: &mut Events) {
    world.spawn(entity()
        .with(Balloon(balloon_type.clone()))
        .with(BasePosition(x, y))
        .with(Position(x, y))
        .with(Interactable())
        .with(Phase(0.0))
        .with(Period(2.0))
        .with(match balloon_type {
            BalloonType::RedBalloon => Sprite::sprite("balloon_red", 6),
            BalloonType::BlueBalloon => Sprite::sprite("balloon_blue", 6),
            BalloonType::GreenBalloon => Sprite::sprite("balloon_green", 6)
        })
        .with(Shape::bbox(0.0, 0.0, 12.0, 12.0))
    );
}

#[system]
fn spawn_pop(&SpawnBalloonPop(x, y): &SpawnBalloonPop, world: &mut Entities, events: &mut Events) {
    let pop_id = world.spawn(entity()
        .with(Position(x, y))
        .with(Sprite::sprite("balloon_pop_small", 6))
        .with(Period(0.25))
        .with(Phase(0.0))
        .with(Animation {
            sprites: vec!["balloon_pop_small", "balloon_pop_large", "balloon_pop_small"],
            layer: 6
        })
    );
    events.schedule("Game", Duration::from_millis(250), Destroy(pop_id));
}

#[system]
fn collide_balloon(Collided(first, second, _push): &Collided, world: &mut Entities, events: &mut Events) {
    world.apply_to_pair(first, second, |Hero(), (Balloon(balloon_type), Position(x, y))| {
        collide_with_balloon(second, events, x, y, &balloon_type);
    });
    world.apply_to_pair(second, first, |Hero(), (Balloon(balloon_type), Position(x, y))| {
        collide_with_balloon(first, events, x, y, &balloon_type);
    });
}

#[system]
fn bob(_dt: &Duration, world: &mut Entities, _events: &mut Events) {
    world.apply(|(Balloon(_), Phase(phase), BasePosition(x, y))| {
        if 0.25 < phase && phase < 0.50 {
            Position(x, y - 1.0)
        }
        else if 0.75 < phase && phase < 1.00 {
            Position(x, y + 1.0)
        }
        else {
            Position(x, y)
        }
    })
}

fn collide_with_balloon(second: &EntityId, events: &mut Events, x: f64, y: f64, balloon_type: &BalloonType) {
    events.fire(Destroy(*second));
    events.fire(SpawnBalloonPop(x, y));
    match balloon_type {
        BalloonType::RedBalloon => events.fire(BuyDouble()),
        BalloonType::GreenBalloon => events.fire(BuyMetamultiplier()),
        BalloonType::BlueBalloon => events.fire(BuyExtend()),
    }
}