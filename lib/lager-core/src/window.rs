use core::time::Duration;

use heapless::Vec;

use crate::{InputEvent, Storage, Widget};

pub const MAX_WIDGET_COUNT: usize = 16;

pub trait Window<FB, C> {
    type Key;
    type Id;

    fn open(&mut self, storage: &mut dyn Storage);

    fn input(&mut self, event: InputEvent<Self::Key>) -> Option<Self::Id>;

    fn process(&mut self, delta: Duration);

    fn render(&self) -> Vec<&dyn Widget<FB, C>, MAX_WIDGET_COUNT>;

    fn close(&mut self, storage: &mut dyn Storage);
}
