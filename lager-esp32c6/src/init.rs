use embedded_graphics::pixelcolor::Rgb565;
use embedded_hal_bus::spi::ExclusiveDevice;
use esp_hal::delay::Delay;
use esp_hal::gpio::{
    AnyPin,
    Input,
    InputConfig,
    Level,
    Output,
    OutputConfig,
    Pull,
};
use esp_hal::peripherals::SPI2;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::{Instant, Rate};
use lager::drivers::{ButtonModuleDetector, KeyMap, MatrixKeyboard};
use lager::hardware::{FrameBuffer, init_st7735s_display};
use lager::modules::LedModule;
use lager::{Display, Key, ModuleId, Time};

pub struct Esp32c6Time;

impl Time for Esp32c6Time {
    fn now_micros(&self) -> u64 {
        Instant::now().duration_since_epoch().as_micros()
    }
}

pub fn init_keyboard<'a, const X: usize, const Y: usize>(
    row_pins: [AnyPin<'a>; Y],
    col_pins: [AnyPin<'a>; X],
    keymap: KeyMap<Key>,
) -> MatrixKeyboard<Output<'a>, Input<'a>, Key, X, Y> {
    let out_cfg = OutputConfig::default();
    let in_cfg = InputConfig::default().with_pull(Pull::Down);

    MatrixKeyboard::new(
        row_pins.map(|p| Output::new(p, Level::Low, out_cfg)),
        col_pins.map(|p| Input::new(p, in_cfg)),
        keymap,
    )
}

pub struct DisplayPins<'a> {
    pub spi2: SPI2<'a>,
    pub sck: AnyPin<'a>,
    pub mosi: AnyPin<'a>,
    pub cs: AnyPin<'a>,
    pub dc: AnyPin<'a>,
    pub rst: AnyPin<'a>,
}

pub fn init_display(
    pins: DisplayPins<'_>,
    background_color: Rgb565,
) -> impl Display<FrameBuffer = FrameBuffer> {
    let spi = Spi::new(
        pins.spi2,
        SpiConfig::default().with_frequency(Rate::from_mhz(60)),
    )
    .unwrap()
    .with_sck(pins.sck)
    .with_mosi(pins.mosi);

    let output = OutputConfig::default();

    let cs_pin = Output::new(pins.cs, Level::High, output);
    let spi_device = ExclusiveDevice::new_no_delay(spi, cs_pin).unwrap();

    let reset_pin = Output::new(pins.rst, Level::High, output);
    let dc_pin = Output::new(pins.dc, Level::Low, output);

    init_st7735s_display(
        spi_device,
        reset_pin,
        dc_pin,
        Delay::new(),
        background_color,
    )
}

pub fn init_module_detector<'a>(
    input_pin: AnyPin<'a>,
    output_pin: AnyPin<'a>,
) -> ButtonModuleDetector<Input<'a>, ModuleId> {
    Output::new(output_pin, Level::High, OutputConfig::default());
    let in_cfg = InputConfig::default().with_pull(Pull::Down);
    let input_pin = Input::new(input_pin, in_cfg);
    ButtonModuleDetector::<_, ModuleId>::new(input_pin)
}

pub fn init_led_module(led_pins: [AnyPin<'_>; 3]) -> LedModule<Output<'_>> {
    let out_cfg = OutputConfig::default();
    let led_pins = led_pins.map(|pin| Output::new(pin, Level::Low, out_cfg));
    LedModule::new(led_pins)
}
