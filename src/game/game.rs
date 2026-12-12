use crate::app::pandamonium::ToTitlescreen;
use crate::component::graphics::Sprite;
use crate::component::physics::Position;
use crate::entities::failureballs::SpawnFailureBall;
use crate::entities::load_map;
use crate::entities::message::DisplayMessage;
use crate::entities::radial::SpawnBonusBalls;
use crate::entities::timebonus::SpawnTimeBonus;
use crate::game::flashlamps::setup_flashlamps;
use crate::game::hud;
use crate::game::hud::{setup_hud, update_bonus, update_metamultiplier};
use crate::screens::screen::Screen;
use derive::{Constant, Event};
use engine::assets::Assets;
use engine::entities::entity::{entity, Entities};
use engine::events::dispatcher::Dispatcher;
use engine::events::event::{Event, Events};
use engine::events::input::ButtonPressed;
use engine::events::spawner::Spawner;
use engine::events::timer::TimerId;
use engine::renderer::asset_renderer::AssetRenderer;
use rust_libretro::types::JoypadState;
use std::rc::Rc;
use std::time::Duration;

const GAME_WINDOW_START_X: i32 = 12;
const GAME_WINDOW_TOP_Y: i32 = 12;

#[derive(Event)]
pub struct StartLevel(pub String);

#[derive(Event)]
pub struct IncreaseMultiplier();

#[derive(Event)]
pub struct ApplyMultiplierIncrease();

#[derive(Event)]
pub struct ResetMultiplier();

#[derive(Event)]
pub struct IncreaseMetamultiplier();

#[derive(Event)]
pub struct ApplyMetamultiplierIncrease();

#[derive(Event)]
pub struct BuyMetamultiplier();

#[derive(Event)]
pub struct BuyBonus();

#[derive(Event)]
pub struct BuyExtend();

#[derive(Event)]
pub struct CompleteLevel(pub String);

#[derive(Event)]
pub struct Failed();

#[derive(Event)]
pub struct Score(pub u32);

#[derive(Event)]
pub struct DoubleScore();

#[derive(Event)]
pub struct UpdateScore(pub u32);

#[derive(Event)]
pub struct Pay(pub u32);

#[derive(Event)]
pub struct Pause();

#[derive(Event)]
pub struct Unpause();

#[derive(Clone, Constant)]
pub enum Character {
    Bluu,
    Redd
}

#[derive(Clone, Constant)]
pub struct Options {
    pub character: Character
}

enum Buyable {
    Metamultiplier,
    Double,
    Extend
}

pub struct Game {
    assets: Rc<Assets>,
    world: Entities,
    dispatcher: Rc<Dispatcher>,
    spawner: Rc<Spawner>,
    bonus: u32,
    metamultiplier: u32,
    bonus_limit: u32,
    score: u32,
    paused: bool,
    game_over_timer: TimerId,
    flashlamp_timers: Vec<TimerId>,
    current_level: String,
    character: Character
}

impl Game {
    pub fn new(character: Character, assets: &Rc<Assets>, dispatcher: Rc<Dispatcher>, spawner: Rc<Spawner>) -> Self {
        Game {
            assets: assets.clone(),
            world: Entities::new(),
            dispatcher,
            spawner,
            bonus: 1,
            metamultiplier: 1,
            bonus_limit: 5,
            score: 0,
            paused: false,
            game_over_timer: TimerId::MAX,
            flashlamp_timers: Vec::new(),
            current_level: String::new(),
            character
        }
    }

    fn load_map(&mut self, map: &String, events: &mut Events) {
        events.clear_schedule("Game");
        events.fire(Unpause());

        self.world = Entities::new();

        self.world.spawn(entity()
            .with(Options { character: self.character.clone() }));

        match self.assets.maps.get(map) {
            Some(map) => load_map(map, &self.spawner, events),
            None => panic!("Map {map} could not be found")
        };

        self.current_level = map.clone();

        self.flashlamp_timers = setup_flashlamps(events);
        setup_hud(events, &self.score, &self.bonus, &self.metamultiplier, &self.bonus_limit);
        self.game_over_timer = events.schedule("Game", Duration::from_secs_f64(12.4), Failed());
        events.fire(SpawnTimeBonus(12.4));
    }

    fn set_bonus(&mut self, bonus: u32, events: &mut Events) {
        self.bonus = bonus;
        update_bonus(&self.bonus, &self.bonus_limit, events);
    }

    fn set_metamultiplier(&mut self, metamultiplier: u32, events: &mut Events) {
        self.metamultiplier = metamultiplier;
        update_metamultiplier(&self.metamultiplier, events);
    }

    fn buy(&mut self, buyable: &Buyable, events: &mut Events) {
        if self.bonus == self.bonus_limit {
            match buyable {
                Buyable::Double => events.fire(DoubleScore()),
                Buyable::Metamultiplier => {
                    events.fire(IncreaseMetamultiplier());
                },
                Buyable::Extend => if self.bonus_limit == 5 {
                    self.bonus_limit = 10
                } else {
                    events.fire(IncreaseMetamultiplier());
                    events.fire(DoubleScore());
                }
            }
        }
        else {
            match self.bonus {
                2 => events.fire(Score(100)),
                3 => events.fire(Score(250)),
                4 => events.fire(Score(500)),
                5 => events.fire(Score(1000)),
                6 => events.fire(Score(2500)),
                7 => events.fire(Score(5000)),
                8 => events.fire(Score(10000)),
                9 => events.fire(Score(25000)),
                _otherwise => events.fire(Score(10))
            }
        }
        events.fire(ResetMultiplier());
    }
}

impl Screen for Game {
    fn on_event(&mut self, event: &Event, events: &mut Events) {
        event.apply(|ButtonPressed(button)| {
            if button == &JoypadState::SELECT {
                self.paused = !self.paused;
            }
        });

        event.apply(|Pause()| { self.paused = true; });
        event.apply(|Unpause()| { self.paused = false; });
        event.apply(|StartLevel(map)| self.load_map(map, events));

        event.apply(|Score(score)| {
            self.score += score * self.bonus * self.metamultiplier;
            events.fire(UpdateScore(self.score))
        });

        event.apply(|DoubleScore()| {
            self.score += self.score;
            events.fire(UpdateScore(self.score))
        });

        event.apply(|Pay(cost)| {
            self.score -= cost;
            events.fire(UpdateScore(self.score));
        });

        event.apply(|UpdateScore(score)| {
            hud::update_score(score, events);
        });

        event.apply(|Failed()| {
            events.cancel("Game", &self.game_over_timer);
            self.flashlamp_timers.iter().for_each(|timer_id| events.cancel("Game", timer_id));


            if self.bonus == 1 {
                events.fire(DisplayMessage("Game over!".to_string()));
                events.schedule("Game", Duration::from_secs_f64(1.5), ToTitlescreen());
            } else {
                events.fire(ResetMultiplier());
                events.fire(DisplayMessage("Too bad!".to_string()));
                events.schedule("Game", Duration::from_secs_f64(1.5), StartLevel(self.current_level.clone()));
            }
        });

        event.apply(|IncreaseMultiplier()| {
            if self.bonus_limit == 5
            {
                match self.bonus {
                    1 => events.fire(SpawnBonusBalls(140.0, 188.0, vec!["small_ball_red"], 5)),
                    2 => events.fire(SpawnBonusBalls(142.0, 191.0, vec!["small_ball_orange"], 5)),
                    3 => events.fire(SpawnBonusBalls(144.0, 194.0, vec!["small_ball_yellow"], 5)),
                    4 => events.fire(SpawnBonusBalls(144.0, 197.0, vec!["small_ball_green"], 5)),
                    _ => {}
                }
            }
            else {
                match self.bonus {
                    1 => events.fire(SpawnBonusBalls(140.0, 188.0, vec!["small_ball_red"], 5)),
                    2 => events.fire(SpawnBonusBalls(140.0, 191.0, vec!["small_ball_orange"], 5)),
                    3 => events.fire(SpawnBonusBalls(144.0, 191.0, vec!["small_ball_orange"], 5)),
                    4 => events.fire(SpawnBonusBalls(140.0, 194.0, vec!["small_ball_yellow"], 5)),
                    5 => events.fire(SpawnBonusBalls(144.0, 194.0, vec!["small_ball_yellow"], 5)),
                    6 => events.fire(SpawnBonusBalls(148.0, 194.0, vec!["small_ball_yellow"], 5)),
                    7 => events.fire(SpawnBonusBalls(140.0, 197.0, vec!["small_ball_green"], 5)),
                    8 => events.fire(SpawnBonusBalls(144.0, 197.0, vec!["small_ball_green"], 5)),
                    9 => events.fire(SpawnBonusBalls(148.0, 197.0, vec!["small_ball_green"], 5)),
                    _ => {}
                }
            }
            events.schedule("Game", Duration::from_secs_f64(1.0), ApplyMultiplierIncrease());
        });

        event.apply(|IncreaseMetamultiplier()| {
            {
                match self.metamultiplier {
                    1 => events.fire(SpawnBonusBalls(128.0, 188.0, vec!["small_ball_red"], 5)),
                    2 => events.fire(SpawnBonusBalls(130.0, 191.0, vec!["small_ball_orange"], 5)),
                    3 => events.fire(SpawnBonusBalls(132.0, 194.0, vec!["small_ball_yellow"], 5)),
                    4 => events.fire(SpawnBonusBalls(132.0, 197.0, vec!["small_ball_green"], 5)),
                    _ => {}
                }
            }
            events.schedule("Game", Duration::from_secs_f64(1.0), ApplyMetamultiplierIncrease());
        });

        event.apply(|ApplyMultiplierIncrease()| {
            self.set_bonus((self.bonus + 1).clamp(1, self.bonus_limit), events);
        });

        event.apply(|ResetMultiplier()| {
            drop_miniballs(self.bonus, self.bonus_limit, events);
            self.set_bonus(1, events);
        });

        event.apply(|ApplyMetamultiplierIncrease()| {
            self.set_metamultiplier((self.metamultiplier + 1).clamp(1, 5), events);
        });

        event.apply(|BuyMetamultiplier()| {
            self.buy(&Buyable::Metamultiplier, events);
        });

        event.apply(|BuyBonus()| {
            self.buy(&Buyable::Double, events);
        });

        event.apply(|BuyExtend()| {
            self.buy(&Buyable::Extend, events);
        });

        event.apply(|CompleteLevel(map)| {
            events.cancel("Game", &self.game_over_timer);
            self.flashlamp_timers.iter().for_each(|timer_id| events.cancel("Game", timer_id));

            events.schedule("Game", Duration::from_secs_f64(1.5), StartLevel(map.clone()));
        });

        if !self.paused
        {
            event.apply(|dt| events.elapse("Game", *dt));
            event.dispatch(&self.dispatcher, &mut self.world, events);
        }
    }

    fn draw(&mut self, renderer: &mut AssetRenderer) {
        renderer.clear_sprites();
        let mut sprites: Vec<(Sprite, Position)> = self.world.collect();
        sprites.sort_by_key(|(sprite, _)| sprite.layer());
        let (below_hud, above_hud): (Vec<(Sprite, Position)>, Vec<(Sprite, Position)>) =
            sprites.into_iter().partition(|(sprite, _)| sprite.layer() <= 100);
        draw_sprites(&below_hud, renderer);
        renderer.draw_hud();
        draw_sprites(&above_hud, renderer);
    }
}

fn draw_sprites(sprites: &Vec<(Sprite, Position)>, renderer: &mut AssetRenderer) {
    sprites.iter()
        .for_each(|(sprite, Position(x, y))| {
            let x = x.round() as i32 + GAME_WINDOW_START_X;
            let y = y.round() as i32 + GAME_WINDOW_TOP_Y;
            match sprite {
                Sprite::NamedSprite(sprite, _, flip) => renderer.draw_sprite(sprite, x, y, *flip),
                Sprite::TileSprite(tileset, id, _) => renderer.draw_tile(tileset, *id, x, y),
                Sprite::Text(text, spritefont, alignment, _) => renderer.draw_text(text, spritefont, x, y, *alignment),
            }
        });
}

fn drop_miniballs(bonus: u32, bonus_limit: u32, events: &mut Events) {
    if bonus_limit == 5 {
        if bonus > 1 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_red".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 188.0) });
            }
        }
        if bonus > 2 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_orange".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (142.0, 191.0) });
            }
        }
        if bonus > 3 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_yellow".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 194.0) });
            }
        }
        if bonus > 4 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_green".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 197.0) });
            }
        }
    }
    else {
        if bonus > 1 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_red".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 188.0) });
            }
        }
        if bonus > 2 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_orange".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 191.0) });
            }
        }
        if bonus > 3 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_orange".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 191.0) });
            }
        }
        if bonus > 4 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_yellow".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 194.0) });
            }
        }
        if bonus > 5 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_yellow".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 194.0) });
            }
        }
        if bonus > 6 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_yellow".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (148.0, 194.0) });
            }
        }
        if bonus > 7 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_green".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (140.0, 197.0) });
            }
        }
        if bonus > 8 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_green".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (144.0, 197.0) });
            }
        }
        if bonus > 9 {
            for _ in 0..3 {
                events.fire(SpawnFailureBall { sprite: "small_ball_green".to_string(), dx: rand::random_range(-200.0..200.0), dy: 0.0, position: (148.0, 197.0) });
            }
        }
    }
}