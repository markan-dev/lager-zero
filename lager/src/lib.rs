#![no_std]

pub use lager_core::App;

pub mod drivers;
pub mod hardware;
pub mod modules;
pub mod widgets;

mod color_palette;
mod common_modules;
mod delta_timer;
mod embedded_graphics_ui;
mod key;
mod module_id;

pub use color_palette::*;
pub use common_modules::*;
pub use delta_timer::*;
pub use embedded_graphics_ui::*;
pub use key::*;
pub use module_id::*;
