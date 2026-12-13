use crate::app::pandamonium::{ToHighScoreScreen, ToTitlescreen};
use crate::component::graphics::Sprite;
use crate::component::physics::Position;
use crate::entities::load_map;
use crate::entities::message::DisplayMessage;
use crate::entities::timebonus::SpawnTimeBonus;
use crate::game::flashlamps::setup_flashlamps;
use crate::game::hud::setup_hud;
use crate::game::score;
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
pub struct BuyDouble();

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
pub struct DoubleLimit();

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

pub enum Buyable {
    Metamultiplier,
    Double,
    Extend
}

pub struct Game {
    assets: Rc<Assets>,
    world: Entities,
    dispatcher: Rc<Dispatcher>,
    spawner: Rc<Spawner>,
    pub bonus: u32,
    pub metamultiplier: u32,
    pub bonus_limit: u32,
    pub score: u32,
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


}

impl Screen for Game {
    fn on_event(&mut self, event: &Event, events: &mut Events) {
        event.apply(|ButtonPressed(button)| {
            if button == &JoypadState::SELECT {
                self.paused = !self.paused;
            }
            if button == &JoypadState::START {
                events.fire(ToTitlescreen());
            }
        });

        event.apply(|Pause()| { self.paused = true; });
        event.apply(|Unpause()| { self.paused = false; });
        event.apply(|StartLevel(map)| self.load_map(map, events));

        score::score(self, event, events);

        event.apply(|Failed()| {
            events.cancel("Game", &self.game_over_timer);
            self.flashlamp_timers.iter().for_each(|timer_id| events.cancel("Game", timer_id));


            if self.bonus == 1 {
                events.fire(DisplayMessage("Game over!".to_string()));
                events.schedule("Game", Duration::from_secs_f64(1.5), ToHighScoreScreen(self.score));
            } else {
                events.fire(ResetMultiplier());
                events.fire(DisplayMessage("Too bad!".to_string()));
                events.schedule("Game", Duration::from_secs_f64(1.5), StartLevel(self.current_level.clone()));
            }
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