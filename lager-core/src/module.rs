use core::time::Duration;

use heapless::Vec;

use crate::{InputEvent, Storage, Widget};

pub const MAX_WIDGET_COUNT: usize = 16;

pub trait Module<FB, C> {
    type Key;

    fn mount(&mut self, storage: &mut dyn Storage);

    fn input(&mut self, event: InputEvent<Self::Key>);

    fn process(&mut self, delta: Duration);

    fn render(&self) -> Vec<&dyn Widget<FB, C>, MAX_WIDGET_COUNT>;

    fn unmount(&mut self, storage: &mut dyn Storage);
}
