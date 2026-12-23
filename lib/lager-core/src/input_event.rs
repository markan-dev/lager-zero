#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent<K> {
    Pressed(K),
    Released(K),
}

impl<K> InputEvent<K> {
    pub fn map_key<U, F>(self, f: F) -> Option<InputEvent<U>>
    where
        F: FnOnce(K) -> Option<U>,
    {
        match self {
            Self::Pressed(key) => f(key).map(InputEvent::Pressed),
            Self::Released(key) => f(key).map(InputEvent::Released),
        }
    }
}
