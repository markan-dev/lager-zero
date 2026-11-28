use core::time::Duration;

use embedded_graphics::prelude::*;
use heapless::Vec;
use lager_core::{InputEvent, MAX_WIDGET_C, Module, Storage};

use crate::Key;
use crate::ui::Widget;

const OPTIONS: [&str; 4] = ["Lager", "Zero", "in", "Rust"];

#[derive(Default)]
pub struct BaseModule {
    selected: usize,
}

impl BaseModule {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl<'a> Module<Key, Widget<'a>> for BaseModule {
    fn mount(&mut self, _storage: &mut dyn Storage) {}

    fn input(&mut self, event: InputEvent<Key>) {
        let offset = match event {
            InputEvent::Pressed(Key::Up) => -1,
            InputEvent::Pressed(Key::Down) => 1,
            _ => return,
        };
        self.selected = self
            .selected
            .saturating_add_signed(offset)
            .min(OPTIONS.len().saturating_sub(1));
    }

    fn process(&mut self, _delta: Duration) {}

    fn render(&self) -> Vec<Widget<'a>, MAX_WIDGET_C> {
        [
            Widget::Title("Lager"),
            Widget::List {
                pos: Point::new(5, 20),
                items: &OPTIONS,
                selected: self.selected,
            },
        ]
        .into()
    }

    fn unmount(&mut self, _storage: &mut dyn Storage) {}
}
