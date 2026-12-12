use crate::app::savegame::Savegame;
use crate::game::game::{Character, Game, StartLevel};
use crate::screens::highscore::HighScoreScreen;
use crate::screens::info::InfoScreen;
use crate::screens::loading::LoadingScreen;
use crate::screens::screen::Screen;
use crate::screens::title::TitleScreen;
use derive::Event;
use engine::assets::map::Map;
use engine::assets::Assets;
use engine::events::dispatcher::Dispatcher;
use engine::events::event::{Event, Events};
use engine::events::input::fire_input_events;
use engine::events::spawner::Spawner;
use engine::renderer::asset_renderer::AssetRenderer;
use engine::retroarch::{Application, ApplicationProperties};
use rust_libretro::contexts::{AudioContext, GetMemoryDataContext, GetMemorySizeContext};
use rust_libretro::input_descriptors;
use rust_libretro::sys::{retro_input_descriptor, RETRO_DEVICE_ID_JOYPAD_A, RETRO_DEVICE_ID_JOYPAD_DOWN, RETRO_DEVICE_ID_JOYPAD_LEFT, RETRO_DEVICE_ID_JOYPAD_RIGHT, RETRO_DEVICE_ID_JOYPAD_START, RETRO_DEVICE_ID_JOYPAD_UP, RETRO_DEVICE_JOYPAD};
use rust_libretro::types::JoypadState;
use std::ffi::{c_uint, c_void};
use std::rc::Rc;
use std::time::Duration;
use tracing_appender::non_blocking::WorkerGuard;

pub struct Pandamonium {
    assets: Rc<Assets>,
    previous_joypad_state: JoypadState,
    dispatcher: Rc<Dispatcher>,
    spawner: Rc<Spawner>,
    screen: Box<dyn Screen>,
    savegame: Savegame,
    _logger_worker: Option<WorkerGuard>
}

#[derive(Event)]
pub struct StartGame(pub Character);

#[derive(Event)]
pub struct ToTitlescreen();

#[derive(Event)]
pub struct ToInfoscreen();

#[derive(Event)]
pub struct ToHighScoreScreen(pub u32);

#[derive(Event)]
pub struct BeforeUpdate();

#[derive(Event)]
pub struct AfterUpdate();

const INPUT_DESCRIPTORS: &[retro_input_descriptor] = &input_descriptors!(
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_UP, "Up" },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_DOWN, "Down" },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_LEFT, "Left" },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_RIGHT, "Right" },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_A, "Jump" },
    { 0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_START, "Start" },
);

impl Application for Pandamonium {
    fn new(assets: Rc<Assets>, logger_worker: Option<WorkerGuard>) -> Self {
        Pandamonium {
            assets: assets.clone(),
            dispatcher: Rc::new(Dispatcher::discover()),
            spawner: Rc::new(Spawner::discover()),
            previous_joypad_state: JoypadState::empty(),
            screen: Box::new(LoadingScreen()),
            savegame: Savegame::new(),
            _logger_worker: logger_worker
        }
    }
    
    fn update(&mut self, input: JoypadState, delta_time: u64, renderer: &mut AssetRenderer, events: &mut Events) {
        let dt = Duration::from_micros(delta_time);

        fire_input_events(input, self.previous_joypad_state, events);
        self.process_events(renderer, events);

        events.fire(BeforeUpdate());
        self.process_events(renderer, events);

        events.elapse("Application", dt);
        self.process_events(renderer, events);

        events.fire(dt);
        self.process_events(renderer, events);

        events.fire(AfterUpdate());
        self.process_events(renderer, events);

        self.previous_joypad_state = input;
    }
    
    fn draw(&mut self, renderer: &mut AssetRenderer) {
        self.screen.draw(renderer);
    }

    fn play(&mut self, _ctx: &mut AudioContext) {}

    fn get_memory_data(&mut self, _id: c_uint, _ctx: &mut GetMemoryDataContext) -> *mut c_void {
        &raw const self.savegame as *mut c_void
    }

    fn get_memory_size(&mut self, _id: c_uint, _ctx: &mut GetMemorySizeContext) -> usize {
        size_of::<Savegame>()
    }

    fn properties() -> ApplicationProperties {
        ApplicationProperties {
            width: 384,
            height: 216,
            name: "pandamonium".to_string(),
            input_descriptors: INPUT_DESCRIPTORS,
            extensions: &["panda"],
        }
    }
}

impl Pandamonium {
    fn process_events(&mut self, renderer: &mut AssetRenderer, events: &mut Events) {
        while let Some(event) = events.pop() {
            renderer.on_event(&event, events);
            self.on_event(&event, events);
            self.screen.on_event(&event, events);
        }
    }

    fn on_event(&mut self, event: &Event, events: &mut Events) {
        event.apply(|StartGame(character)| {
            let first_level: String = std::env::var("PANDA_LEVEL").unwrap_or("start".to_string());
            self.screen = Box::new(Game::new(character.clone(), &self.assets, self.dispatcher.clone(), self.spawner.clone()));
            events.fire(StartLevel(first_level));
        });
        event.apply(|ToHighScoreScreen(score)| {
            self.screen = Box::new(HighScoreScreen::new(self.savegame.clone(), *score, events));
        });
        event.apply(|ToTitlescreen()| {
            self.screen = Box::new(TitleScreen::new(events))
        });
        event.apply(|ToInfoscreen()| {
            let map: &Map = self.assets.maps.get("info").unwrap();
            self.screen = Box::new(InfoScreen::new(events, Map::clone(map)));
        });
        event.apply(|new_score| {self.savegame.add_score(new_score)});
    }
}
