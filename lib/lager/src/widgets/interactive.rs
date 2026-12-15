use lager_core::InputEvent;

use crate::Key;

pub trait InteractiveWidget {
    type Event;

    fn input(&mut self, event: InputEvent<Key>) -> Option<Self::Event>;
}
