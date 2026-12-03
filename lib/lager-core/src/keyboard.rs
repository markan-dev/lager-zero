use crate::InputEvent;

pub trait Keyboard {
    type Key;

    #[must_use]
    fn poll_event(&mut self) -> Option<InputEvent<Self::Key>>;
}
