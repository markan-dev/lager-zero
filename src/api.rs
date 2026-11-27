use core::time::Duration;

use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::{Point, Size};
use heapless::Vec;
use strum::AsRefStr;

pub const MAX_WIDGET_C: usize = 10;

pub enum Widget<'a> {
    Title(&'static str),
    List {
        pos: Point,
        items: &'a [&'static str],
        selected: usize,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    Pressed(Key),
    Released(Key),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Ok,
    Back,
}

#[derive(Debug, Clone, Hash, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ModuleId {
    Base,
}

pub trait Keyboard {
    #[must_use]
    fn poll_event(&mut self) -> Option<InputEvent>;
}

pub trait Ui {
    fn render(&mut self, widgets: &[Widget]);
}

pub trait Display {
    type FrameBuffer;

    #[must_use]
    fn buf(&mut self) -> &mut Self::FrameBuffer;

    fn flush(&mut self);
}

pub trait Time {
    #[must_use]
    fn elapsed_time(&mut self) -> Duration;
}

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

    fn render(&self) -> Vec<Widget<'_>, MAX_WIDGET_C>;

    fn unmount(&mut self, storage: &mut dyn Storage);
}

pub trait ModuleDetector {
    #[must_use]
    fn detect(&mut self) -> ModuleId;
}
