use std::time::Duration;
use engine::events::event::{Event, Events};
use engine::renderer::asset_renderer::AssetRenderer;
use crate::app::pandamonium::ToTitlescreen;
use crate::screens::screen::Screen;

pub struct LoadingScreen();

impl Screen for LoadingScreen {
    fn on_event(&mut self, event: &Event, events: &mut Events) {
        event.apply(|dt: &Duration| events.fire(ToTitlescreen()));
    }

    fn draw(&mut self, _renderer: &mut AssetRenderer) {
    }
}