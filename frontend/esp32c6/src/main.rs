#![no_std]
#![no_main]

mod esp32c6_keyboard;
mod esp32c6_time;
mod sdio_storage;
mod spi_display;
mod st7735s_ui;

use esp_hal::main;
use lager::core::Key;
use lager::modules::{BaseModule, Modules};
use lager::{App, DeltaTimer, ResistanceModuleDetector};

use crate::esp32c6_keyboard::Esp32c6Keyboard;
use crate::esp32c6_time::Esp32c6Time;
use crate::sdio_storage::SdioStorage;
use crate::spi_display::{ST7735sDisplay, SpiPins};
use crate::st7735s_ui::ST7735sUi;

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

    let row_pins = [
        peripherals.GPIO11.into(),
        peripherals.GPIO12.into(),
        peripherals.GPIO13.into(),
    ];

    let col_pins = [
        peripherals.GPIO21.into(),
        peripherals.GPIO22.into(),
        peripherals.GPIO23.into(),
    ];

    let keymap = |key_pos| {
        Some(match key_pos {
            (1, 0) => Key::Up,
            (1, 2) => Key::Down,
            (0, 1) => Key::Left,
            (2, 1) => Key::Right,
            (1, 1) => Key::Ok,
            (2, 0) => Key::Back,
            _ => return None,
        })
    };

    let storage = SdioStorage;

    let display = ST7735sDisplay::new(spi_pins);
    let ui = ST7735sUi::new(display);

    let keyboard = Esp32c6Keyboard::new(row_pins, col_pins, keymap);

    let timer = DeltaTimer::new(Esp32c6Time);

    let module_detector = ResistanceModuleDetector;

    let mut base_module = BaseModule::new();

    let modules = Modules {
        base: &mut base_module,
    };

    let app = App::new(storage, ui, keyboard, timer, module_detector, modules);

    app.run()
}
