#![no_std]
#![no_main]

pub mod modules;

#[allow(unused)]
mod api;

mod app;
mod display;
mod keyboard;
mod module_detector;
mod storage;
mod time;
mod ui;

use esp_hal::main;

use crate::api::Key;
use crate::app::App;
use crate::display::{DisplayImpl, SpiPins};
use crate::keyboard::{KeyboardImpl, PinMatrix};
use crate::module_detector::ModuleDetectorMock;
use crate::modules::{BaseModule, Modules};
use crate::storage::StorageMock;
use crate::time::TimeImpl;
use crate::ui::UiImpl;

extern crate panic_halt;
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let spi_pins = SpiPins {
        spi2: peripherals.SPI2,
        sck: peripherals.GPIO6.into(),
        mosi: peripherals.GPIO7.into(),
        cs: peripherals.GPIO10.into(),
        dc: peripherals.GPIO2.into(),
        rst: peripherals.GPIO3.into(),
    };

    let keyboard_pins = PinMatrix {
        rows: [
            peripherals.GPIO11.into(),
            peripherals.GPIO12.into(),
            peripherals.GPIO13.into(),
        ],
        cols: [
            peripherals.GPIO21.into(),
            peripherals.GPIO22.into(),
            peripherals.GPIO23.into(),
        ],
    };

    let keymap = |x, y| {
        Some(match (x, y) {
            (1, 0) => Key::Up,
            (1, 2) => Key::Down,
            (0, 1) => Key::Left,
            (2, 1) => Key::Right,
            (1, 1) => Key::Ok,
            (2, 0) => Key::Back,
            _ => return None,
        })
    };

    let mut base_module = BaseModule::new();

    let modules = Modules {
        base: &mut base_module,
    };

    let display = DisplayImpl::new(spi_pins);
    let ui = UiImpl::new(display);

    let app = App::new(
        StorageMock,
        ui,
        KeyboardImpl::new(keyboard_pins, keymap),
        TimeImpl::new(),
        ModuleDetectorMock,
        modules,
    );

    app.run()
}
