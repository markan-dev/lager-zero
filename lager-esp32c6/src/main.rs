#![no_std]
#![no_main]

mod esp32c6_matrix_keyboard;
mod esp32c6_time;
mod sdio_storage;
mod st7735s_display;

use embedded_graphics::pixelcolor::{Rgb565, WebColors};
use esp_hal::main;
use lager::core::App;
use lager::modules::BaseModule;
use lager::{
    ColorPalette,
    CommonModules,
    DeltaTimer,
    EmbeddedGraphicsUi,
    Key,
    ResistanceModuleDetector,
};

use crate::esp32c6_matrix_keyboard::Esp32c6MatrixKeyboard;
use crate::esp32c6_time::Esp32c6Time;
use crate::sdio_storage::SdioStorage;
use crate::st7735s_display::{ST7735sDisplay, SpiPins};

extern crate panic_halt;
esp_bootloader_esp_idf::esp_app_desc!();

const fn keymap(key_pos: (usize, usize)) -> Option<Key> {
    match key_pos {
        (1, 0) => Some(Key::Up),
        (1, 2) => Some(Key::Down),
        (0, 1) => Some(Key::Left),
        (2, 1) => Some(Key::Right),
        (1, 1) => Some(Key::Ok),
        (2, 0) => Some(Key::Back),
        _ => None,
    }
}

const COLOR_PALETTE: ColorPalette<Rgb565> = ColorPalette {
    background: Rgb565::CSS_WHITE_SMOKE,
    foreground: Rgb565::CSS_BLACK,
    primary: Rgb565::CSS_BLUE,
    muted: Rgb565::CSS_GRAY,
    accent: Rgb565::CSS_AQUA,
    border: Rgb565::CSS_BLACK,
    secondary: Rgb565::CSS_YELLOW,
};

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

    let storage = SdioStorage;

    let display = ST7735sDisplay::new(spi_pins, COLOR_PALETTE.background);
    let ui = EmbeddedGraphicsUi::new(display, COLOR_PALETTE);

    let keyboard = Esp32c6MatrixKeyboard::new(row_pins, col_pins, keymap);

    let timer = DeltaTimer::new(Esp32c6Time);

    let module_detector = ResistanceModuleDetector;

    let mut base_module = BaseModule::new();

    let modules = CommonModules {
        base: &mut base_module,
    };

    let app = App::new(storage, ui, keyboard, timer, module_detector, modules);

    app.run()
}
