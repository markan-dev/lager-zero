use core::time::Duration;

use crate::api::{FrameBuf, InputEvent, Module, Storage};

pub struct BaseModule {
    last_input_event: InputEvent,
}

impl BaseModule {
    #[must_use]
    pub const fn new(last_input_event: InputEvent) -> Self {
        Self { last_input_event }
    }
}

impl Module for BaseModule {
    fn mount(&mut self, _storage: &mut dyn Storage) {}

    fn input(&mut self, event: InputEvent) {
        self.last_input_event = event;
    }

    fn process(&mut self, _delta: Duration) {}

    fn frame_buf(&self) -> FrameBuf {
        FrameBuf {
            title: self.last_input_event.as_str(),
        }
    }

    fn unmount(&mut self, _storage: &mut dyn Storage) {}
}
