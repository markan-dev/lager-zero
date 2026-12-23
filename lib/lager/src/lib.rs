#![cfg_attr(not(test), no_std)]

pub use lager_core::App;

pub mod widgets;
pub mod windows;

mod color_palette;
mod delta_timer;
mod embedded_graphics_ui;
mod key;

pub use color_palette::*;
pub use delta_timer::*;
pub use embedded_graphics_ui::*;
pub use key::*;
