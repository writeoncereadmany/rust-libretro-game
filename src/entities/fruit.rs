use crate::component::collisions::{Collided, Interactable};
use crate::component::graphics::Sprite;
use crate::component::physics::Position;
use crate::entities::coin::RespawnGhostCoins;
use crate::entities::key::Unlock;
use crate::game::game::{BuyDouble, BuyExtend, BuyMetamultiplier, IncreaseMultiplier, Score};
use derive::{Constant, Event, system, spawn};
use engine::entities::entity::{entity, Entities, EntityId};
use engine::events::event::Events;
use engine::events::spawner::Spawn;
use engine::shapes::shape::Shape;
// Fruit score increasingly for each piece eaten,
// (10, 20, 30, 40)
// and then on collecting the last fruit you get a different bonus:

// Apple (points): score 100 points
// Cherry (ruby): add one to multiplier
// Banana (bell): respawn all coins in the stage
// Watermelon (green balloon): if mult at max, cash it in for +1 metamultiplier, otherwise 100 points
// Grapes (blue balloon): if mult at max, cash it in to increase bonus limit to 10, otherwise points
// Strawberry (red balloon): if mult at max, cash it in for 10,000 pts, otherwise 100 points
// Kiwi (key): unlock all lockboxes and chests
// Orange (points): score 200 points

#[derive(Constant, Clone, Copy)]
struct Fruit();

#[derive(Constant, Clone, Copy)]
enum FruitType {
    Apple,
    Banana,
    Cherry,
    Watermelon,
    Grapes,
    Strawberry,
    Kiwi,
    Orange
}

#[derive(Event)]
struct SpawnFruit(f64, f64, FruitType);

#[derive(Event)]
struct PickupFruit(EntityId);

#[spawn("Apple")]
fn apple(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnFruit(spawn.x, spawn.y, FruitType::Apple));
}

#[spawn("Banana")]
fn banana(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnFruit(spawn.x, spawn.y, FruitType::Banana));
}

#[spawn("Cherry")]
fn cherry(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnFruit(spawn.x, spawn.y, FruitType::Cherry));
}

#[spawn("Watermelon")]
fn watermelon(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnFruit(spawn.x, spawn.y, FruitType::Watermelon));
}

#[spawn("Grapes")]
fn grapes(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnFruit(spawn.x, spawn.y, FruitType::Grapes));
}

#[spawn("Strawberry")]
fn strawberry(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnFruit(spawn.x, spawn.y, FruitType::Strawberry));
}

#[spawn("Kiwi")]
fn kiwi(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnFruit(spawn.x, spawn.y, FruitType::Kiwi));
}

#[spawn("Orange")]
fn orange(spawn: Spawn, events: &mut Events) {
    events.fire(SpawnFruit(spawn.x, spawn.y, FruitType::Orange));
}

#[system]
fn spawn_fruit(&SpawnFruit(x, y, fruit): &SpawnFruit, world: &mut Entities, _events: &mut Events) {
    world.spawn(
        entity()
            .with(Fruit())
            .with(fruit)
            .with(Interactable())
            .with(Sprite::sprite(sprite_for(fruit), 5))
            .with(Position(x, y))
            .with(Shape::bbox(0.0, 0.0, 12.0, 12.0))
    );
}

#[system]
fn pickup_fruit(Collided(first, second, _): &Collided, world: &mut Entities, events: &mut Events) {
    world.apply_to(first, |Fruit()| events.fire(PickupFruit(*first)));
    world.apply_to(second, |Fruit()| events.fire(PickupFruit(*second)));
}

#[system]
fn collect_fruit(PickupFruit(id): &PickupFruit, world: &mut Entities, events: &mut Events) {
    if let Some(fruit_type) = world.delete(id) {
        match world.collect::<Fruit>().len() {
            0 => match fruit_type {
                FruitType::Apple => events.fire(Score(100)),
                FruitType::Orange => events.fire(Score(200)),
                FruitType::Banana => events.fire(RespawnGhostCoins()),
                FruitType::Kiwi => events.fire(Unlock()),
                FruitType::Cherry => events.fire(IncreaseMultiplier()),
                FruitType::Watermelon => events.fire(BuyMetamultiplier()),
                FruitType::Grapes => events.fire(BuyExtend()),
                FruitType::Strawberry => events.fire(BuyDouble()),
            },
            1 => events.fire(Score(40)),
            2 => events.fire(Score(30)),
            3 => events.fire(Score(20)),
            _otherwise => events.fire(Score(10)),
        }
    }
}

fn sprite_for(fruit_type: FruitType) -> &'static str {
    match fruit_type {
        FruitType::Apple => "apple",
        FruitType::Banana => "banana",
        FruitType::Cherry => "cherry",
        FruitType::Watermelon => "watermelon",
        FruitType::Grapes => "grapes",
        FruitType::Strawberry => "strawberry",
        FruitType::Kiwi => "kiwi",
        FruitType::Orange => "orange"
    }
}