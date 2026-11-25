use core::time::Duration;

#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
}

impl InputEvent {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Ok => "Ok",
            Self::Back => "Back",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FrameBuf {
    pub title: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleId(pub usize);

pub trait Keyboard {
    #[must_use]
    fn poll_event(&mut self) -> Option<InputEvent>;
}

pub trait Ui {
    fn render(&mut self, buf: FrameBuf);
}

pub trait Time {
    #[must_use]
    fn elapsed_time(&mut self) -> Duration;
}

#[allow(unused)]
pub trait Storage {
    #[must_use]
    fn read(&mut self, key: &str, buf: &mut [u8]) -> usize;

    fn write(&mut self, key: &str, data: &[u8]);

    fn delete(&mut self, key: &str);
}

pub trait Module {
    fn mount(&mut self, storage: &mut dyn Storage);

    fn input(&mut self, event: InputEvent);

    fn process(&mut self, delta: Duration);

    #[must_use]
    fn frame_buf(&self) -> FrameBuf;

    fn unmount(&mut self, storage: &mut dyn Storage);
}

pub trait ModuleDetector {
    #[must_use]
    fn detect(&mut self) -> ModuleId;
}
