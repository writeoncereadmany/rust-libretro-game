use std::time::Duration;
use crate::app::pandamonium::ToTitlescreen;
use crate::screens::screen::Screen;
use engine::assets::map::Map;
use engine::events::event::{Event, Events};
use engine::events::input::ButtonPressed;
use engine::renderer::asset_renderer::AssetRenderer;
use rust_libretro::types::JoypadState;

pub struct InfoScreen(Map);

impl InfoScreen {
    pub fn new(events: &mut Events, map: Map) -> Self {
        events.schedule("Info", Duration::from_secs(15), ToTitlescreen());
        InfoScreen(map)
    }
}

impl Screen for InfoScreen {
    fn on_event(&mut self, event: &Event, events: &mut Events) {
        event.apply(|&dt| events.elapse("Info", dt));
        event.apply(|ButtonPressed(button)| {
            if button == &JoypadState::START || button == &JoypadState::SELECT{
                events.clear_schedule("Info");
                events.fire(ToTitlescreen())
            }
        });
    }

    fn draw(&mut self, renderer: &mut AssetRenderer) {
        renderer.clear();
        let InfoScreen(map) = self;
        for tile in map.tiles.iter() {
            renderer.draw_background_tile(&tile.tile_set_name, tile.id, tile.x * map.tile_width, tile.y * map.tile_height);
        }
        for object in map.objects.iter() {
            renderer.draw_background_tile(&object.tile_set_name, object.id, object.x as i32, object.y as i32);
        }
        renderer.clear_sprites();
    }
}
