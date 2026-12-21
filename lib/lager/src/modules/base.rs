use core::convert::Infallible;
use core::time::Duration;

use embedded_graphics::prelude::*;
use heapless::Vec;
use lager_core::{InputEvent, MAX_WIDGET_COUNT, Module, Storage, Widget};

use crate::widgets::{InteractiveWidget, ListWidget, TitleWidget};
use crate::{ColorPalette, Key};

const LIST_ITEMS: [&str; 4] = ["LAGER", "ZERO", "IN", "RUST"];

pub struct BaseModuleUi {
    title: TitleWidget,
    options: ListWidget<4, 8>,
}

pub struct BaseModule {
    ui: BaseModuleUi,
}

impl BaseModule {
    #[must_use]
    pub fn new() -> Self {
        Self {
            ui: BaseModuleUi {
                title: TitleWidget::new("Base Module", 20),
                options: ListWidget::new(
                    &LIST_ITEMS,
                    None,
                    Point::new(5, 25),
                    5,
                    0,
                ),
            },
        }
    }
}

impl Default for BaseModule {
    fn default() -> Self {
        Self::new()
    }
}

impl<FB, C> Module<FB, ColorPalette<C>> for BaseModule
where
    FB: DrawTarget<Color = C, Error = Infallible>,
    C: PixelColor,
{
    type Key = Key;

    fn mount(&mut self, _storage: &mut dyn Storage) {}

    fn input(&mut self, event: InputEvent<Key>) {
        let _ = self.ui.options.input(event);
    }

    fn process(&mut self, _delta: Duration) {}

    fn render(
        &self,
    ) -> Vec<&dyn Widget<FB, ColorPalette<C>>, MAX_WIDGET_COUNT> {
        Vec::from_array([&self.ui.title, &self.ui.options])
    }

    fn unmount(&mut self, _storage: &mut dyn Storage) {}
}
