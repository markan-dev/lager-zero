use embedded_graphics::pixelcolor::{Rgb565, RgbColor};
use embedded_graphics_framebuf::FrameBuf;
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use esp_hal::Blocking;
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
use lager::modules::{BaseModule, LedModule};
use lager::{Key, ModuleId, Time};
use lager_drivers::{
    ButtonModuleDetector,
    KeyMap,
    MatrixKeyboard,
    SpiDisplay,
    SpiStorage,
};
use mipidsi::Builder;
use mipidsi::interface::SpiInterface;
use mipidsi::models::ST7735s;
use mipidsi::options::{Orientation, Rotation};
use static_cell::ConstStaticCell;

const X: usize = 160;
const Y: usize = 128;

static DISPLAY_BUF: ConstStaticCell<[u8; 512]> = ConstStaticCell::new([0; _]);
static FRAME_BUF: ConstStaticCell<[Rgb565; X * Y]> =
    ConstStaticCell::new([Rgb565::BLACK; _]);

pub type ST7735sDisplay<SPI, DC, RST> =
    SpiDisplay<SpiInterface<'static, SPI, DC>, ST7735s, RST, { X * Y }>;

pub struct Esp32c6Time;

impl Time for Esp32c6Time {
    fn now_micros(&self) -> u64 {
        Instant::now().duration_since_epoch().as_micros()
    }
}

pub const fn init_storage() -> SpiStorage {
    SpiStorage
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
) -> ST7735sDisplay<
    ExclusiveDevice<Spi<'_, Blocking>, Output<'_>, NoDelay>,
    Output<'_>,
    Output<'_>,
> {
    let spi = Spi::new(
        pins.spi2,
        SpiConfig::default().with_frequency(Rate::from_mhz(60)),
    )
    .unwrap()
    .with_sck(pins.sck)
    .with_mosi(pins.mosi);

    let output = OutputConfig::default();

    let cs = Output::new(pins.cs, Level::High, output);
    let dc = Output::new(pins.dc, Level::Low, output);
    let rst = Output::new(pins.rst, Level::High, output);

    let spi_device = ExclusiveDevice::new_no_delay(spi, cs).unwrap();
    let interface = SpiInterface::new(spi_device, dc, DISPLAY_BUF.take());
    let mut delay = Delay::new();

    let display = Builder::new(ST7735s, interface)
        .reset_pin(rst)
        .display_size(Y as u16, X as u16)
        .orientation(Orientation::new().rotate(Rotation::Deg90))
        .display_offset(2, 1)
        .init(&mut delay)
        .unwrap();

    let frame_buf = FrameBuf::new(FRAME_BUF.take(), X, Y);

    SpiDisplay::new(display, frame_buf, background_color)
}

pub struct ModuleDetectorPins<'a> {
    pub input: AnyPin<'a>,
    pub output: AnyPin<'a>,
}

pub fn init_module_detector(
    pins: ModuleDetectorPins<'_>,
) -> ButtonModuleDetector<Input<'_>, ModuleId> {
    Output::new(pins.output, Level::High, OutputConfig::default());

    let in_cfg = InputConfig::default().with_pull(Pull::Down);
    let input_pin = Input::new(pins.input, in_cfg);

    ButtonModuleDetector::<_, ModuleId>::new(input_pin)
}

pub fn init_base_module() -> BaseModule {
    BaseModule::new()
}

pub fn init_led_module(led_pins: [AnyPin<'_>; 3]) -> LedModule<Output<'_>> {
    let out_cfg = OutputConfig::default();
    let led_pins = led_pins.map(|pin| Output::new(pin, Level::Low, out_cfg));

    LedModule::new(led_pins)
}
