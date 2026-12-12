use crate::app::pandamonium::{StartGame, ToHighScoreScreen};
use crate::game::game::Character;
use crate::screens::screen::Screen;
use engine::events::event::{Event, Events};
use engine::events::input::ButtonPressed;
use engine::renderer::asset_renderer::AssetRenderer;
use engine::renderer::spritefont::Alignment;
use engine::renderer::spritefont::HorizontalAlignment::CENTER;
use engine::renderer::spritefont::VerticalAlignment::MIDDLE;
use rust_libretro::types::JoypadState;
use std::time::Duration;

pub struct TitleScreen {
    character: Character,
}

impl TitleScreen {
    pub fn new(events: &mut Events) -> Self {
        events.schedule("Title", Duration::from_secs(10), ToHighScoreScreen(0));
        TitleScreen {
            character: Character::Bluu,
        }
    }
}

impl Screen for TitleScreen {
    fn on_event(&mut self, event: &Event, events: &mut Events) {
        event.apply(|ButtonPressed(button)| {
            if button == &JoypadState::START {
                events.clear_schedule("Title");
                events.fire(StartGame(self.character.clone()))
            }
            if button == &JoypadState::SELECT {
                events.clear_schedule("Title");
                events.fire(ToHighScoreScreen(0))
            }
            if button == &JoypadState::RIGHT {
                self.character = Character::Redd;
            }            
            if button == &JoypadState::LEFT {
                self.character = Character::Bluu;
            }
        });
        event.apply(|&dt| events.elapse("Title", dt));
    }

    fn draw(&mut self, renderer: &mut AssetRenderer) {
        renderer.clear();
        renderer.draw_text(
            "Pandamonium!",
            "Spritefont_Medium",
            192,
            108,
            Alignment::aligned(CENTER, MIDDLE),
        );
        renderer.draw_text(
            match self.character {
                Character::Bluu => "< Play as Bluu  ",
                Character::Redd => "  Play as Redd >",
            },
            "Spritefont_Medium",
            192,
            48,
            Alignment::aligned(CENTER, MIDDLE),
        );
        renderer.draw_sprite("panda_stand", 100, 42, false);
        renderer.draw_sprite("redd_stand", 276, 42, true);
    }
}
