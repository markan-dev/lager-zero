use core::time::Duration;

use heapless::Vec;

use crate::{InputEvent, Storage};

pub const MAX_WIDGET_C: usize = 16;

pub trait Module<K, W> {
    fn mount(&mut self, storage: &mut dyn Storage);

    fn input(&mut self, event: InputEvent<K>);

    fn process(&mut self, delta: Duration);

    fn render(&self) -> Vec<W, MAX_WIDGET_C>;

    fn unmount(&mut self, storage: &mut dyn Storage);
}
