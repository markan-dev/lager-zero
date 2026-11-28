use strum::AsRefStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
}
