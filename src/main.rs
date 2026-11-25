#![no_std]
#![no_main]

pub mod modules;

mod api;
mod app;
mod keyboard;
mod module_detector;
mod storage;
mod time;
mod ui;

extern crate alloc;

use esp_hal::main;
use panic_halt as _;

use crate::api::InputEvent;
use crate::app::App;
use crate::keyboard::{KeyboardImpl, PinMatrix};
use crate::module_detector::ModuleDetectorMock;
use crate::modules::BaseModule;
use crate::storage::StorageMock;
use crate::time::TimeImpl;
use crate::ui::{SpiPins, UiImpl};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    esp_alloc::heap_allocator!(size: 64 * 1024);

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
            (1, 0) => InputEvent::Up,
            (1, 2) => InputEvent::Down,
            (0, 1) => InputEvent::Left,
            (2, 1) => InputEvent::Right,
            (1, 1) => InputEvent::Ok,
            (2, 0) => InputEvent::Back,
            _ => return None,
        })
    };

    let mut base_module = BaseModule::new(InputEvent::Back);

    let app = App::new(
        StorageMock,
        UiImpl::new(spi_pins),
        KeyboardImpl::new(keyboard_pins, keymap),
        TimeImpl::new(),
        ModuleDetectorMock,
        [&mut base_module],
    );

    app.run();
}
