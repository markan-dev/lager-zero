use alloc::boxed::Box;

use embedded_graphics::draw_target::Cropped;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use esp_hal::Blocking;
use esp_hal::delay::Delay;
use esp_hal::gpio::{AnyPin, Level, Output, OutputConfig};
use esp_hal::peripherals::SPI2;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::Rate;
use mipidsi::interface::SpiInterface;
use mipidsi::models::ST7735s;
use mipidsi::options::{Orientation, Rotation};
use mipidsi::{Builder, Display};
use mousefood::prelude::*;
use ratatui::Terminal;
use ratatui::style::Style;
use ratatui::widgets::{Block, Paragraph};
use static_cell::StaticCell;

use crate::api::{FrameBuf, Ui};

const DISPLAY_BUF_LEN: usize = 512;

type DisplaySpi =
    ExclusiveDevice<Spi<'static, Blocking>, Output<'static>, NoDelay>;
type DisplayInterface = SpiInterface<'static, DisplaySpi, Output<'static>>;
type RawDisplay = Display<DisplayInterface, ST7735s, Output<'static>>;
type ShiftedDisplay = Cropped<'static, RawDisplay>;
type DisplayBackend = EmbeddedBackend<'static, ShiftedDisplay, Rgb565>;

static DISPLAY_BUF: StaticCell<[u8; DISPLAY_BUF_LEN]> = StaticCell::new();

pub struct SpiPins {
    pub spi2: SPI2<'static>,
    pub sck: AnyPin<'static>,
    pub mosi: AnyPin<'static>,
    pub cs: AnyPin<'static>,
    pub dc: AnyPin<'static>,
    pub rst: AnyPin<'static>,
}

pub struct UiImpl {
    terminal: Terminal<DisplayBackend>,
}

impl UiImpl {
    pub fn new(pins: SpiPins) -> Self {
        let display: &'static mut RawDisplay =
            Box::leak(Box::new(init_display(pins)));

        let area = Rectangle::new(Point::new(2, 5), Size::new(160, 128));
        let shifted: &'static mut ShiftedDisplay =
            Box::leak(Box::new(display.cropped(&area)));

        let backend =
            EmbeddedBackend::new(shifted, EmbeddedBackendConfig::default());
        let terminal = Terminal::new(backend).expect("terminal init failed");

        Self { terminal }
    }
}

impl Ui for UiImpl {
    fn render(&mut self, buf: FrameBuf) {
        _ = self.terminal.draw(|frame| {
            frame.render_widget(title_widget(&buf), frame.area());
        });
    }
}

fn title_widget(buf: &FrameBuf) -> Paragraph<'static> {
    Paragraph::new(buf.title)
        .centered()
        .style(Style::new().red())
        .block(Block::bordered())
}

fn init_display(pins: SpiPins) -> RawDisplay {
    let spi = Spi::new(
        pins.spi2,
        SpiConfig::default().with_frequency(Rate::from_mhz(20)),
    )
    .expect("invalid SPI config")
    .with_sck(pins.sck)
    .with_mosi(pins.mosi);

    let output = OutputConfig::default();
    let cs = Output::new(pins.cs, Level::High, output);
    let dc = Output::new(pins.dc, Level::Low, output);
    let rst = Output::new(pins.rst, Level::High, output);

    let spi_device =
        ExclusiveDevice::new_no_delay(spi, cs).expect("SPI device init failed");
    let buffer = DISPLAY_BUF.init([0; DISPLAY_BUF_LEN]);
    let interface = SpiInterface::new(spi_device, dc, buffer);

    let mut delay = Delay::new();
    let mut display = Builder::new(ST7735s, interface)
        .reset_pin(rst)
        .display_size(128, 160)
        .orientation(Orientation::new().rotate(Rotation::Deg90))
        .display_offset(2, 1)
        .init(&mut delay)
        .expect("display init failed");

    display.clear(Rgb565::BLACK).expect("display clear failed");
    display
}
