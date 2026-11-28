use core::time::Duration;

use embedded_graphics::prelude::*;
use heapless::Vec;
use lager_core::{InputEvent, Key, MAX_WIDGET_C, Module, Storage, Widget};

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
        let InputEvent::Pressed(key) = event else {
            return;
        };
        let offset = match key {
            Key::Up => -1,
            Key::Down => 1,
            _ => 0,
        };
        self.selected = self
            .selected
            .saturating_add_signed(offset)
            .min(OPTIONS.len().saturating_sub(1));
    }

    fn process(&mut self, _delta: Duration) {}

    fn render(&self) -> Vec<Widget<'a>, MAX_WIDGET_C> {
        Vec::from_array([
            Widget::Title("Lager"),
            Widget::List {
                pos: Point::new(5, 20),
                items: &OPTIONS,
                selected: self.selected,
            },
        ])
    }

    fn unmount(&mut self, _storage: &mut dyn Storage) {}
}
