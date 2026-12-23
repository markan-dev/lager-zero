use core::convert::Infallible;
use core::time::Duration;

use embedded_graphics::prelude::*;
use heapless::Vec;
use lager_core::{InputEvent, MAX_WIDGET_COUNT, Storage, Widget, Window};

use crate::widgets::{
    InteractiveWidget,
    SelectEvent,
    SelectWidget,
    TitleWidget,
};
use crate::windows::WindowId;
use crate::{ColorPalette, Key};

pub struct HomeWindowUi {
    title: TitleWidget,
    options: SelectWidget<WindowId>,
}

pub struct HomeWindow {
    ui: HomeWindowUi,
}

impl HomeWindow {
    #[must_use]
    pub fn new() -> Self {
        Self {
            ui: HomeWindowUi {
                title: TitleWidget::new("Base Module", 20),
                options: SelectWidget::new(Point::new(5, 25), 5),
            },
        }
    }
}

impl Default for HomeWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl<FB, C> Window<FB, ColorPalette<C>> for HomeWindow
where
    FB: DrawTarget<Color = C, Error = Infallible>,
    C: PixelColor,
{
    type Id = WindowId;
    type Key = Key;

    fn open(&mut self, _storage: &mut dyn Storage) {}

    fn input(&mut self, event: InputEvent<Key>) -> Option<Self::Id> {
        if let Some(SelectEvent::Selected(id)) = self.ui.options.input(event) {
            return Some(id);
        }
        None
    }

    fn process(&mut self, _delta: Duration) {}

    fn render(
        &self,
    ) -> Vec<&dyn Widget<FB, ColorPalette<C>>, MAX_WIDGET_COUNT> {
        Vec::from_array([&self.ui.title, &self.ui.options])
    }

    fn close(&mut self, _storage: &mut dyn Storage) {}
}
