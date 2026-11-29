#![no_std]

pub use lager_core as core;

pub mod modules;
pub mod widgets;

mod color_palette;
mod common_modules;
mod delta_timer;
mod embedded_graphics_ui;
mod key;
mod matrix_keyboard;
mod module_id;
mod resistance_module_detector;

pub use color_palette::*;
pub use common_modules::*;
pub use delta_timer::*;
pub use embedded_graphics_ui::*;
pub use key::*;
pub use matrix_keyboard::*;
pub use module_id::*;
pub use resistance_module_detector::*;
