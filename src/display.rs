use embedded_graphics::framebuffer::{Framebuffer, buffer_size};
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::pixelcolor::raw::{BigEndian, RawU16};
use embedded_graphics::prelude::*;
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
use mipidsi::{Builder, Display as MipidsiDisplay};
use static_cell::ConstStaticCell;

use crate::api::Display;

type DisplaySpi =
    ExclusiveDevice<Spi<'static, Blocking>, Output<'static>, NoDelay>;
type DisplayInterface = SpiInterface<'static, DisplaySpi, Output<'static>>;
type ST7735sDisplay =
    MipidsiDisplay<DisplayInterface, ST7735s, Output<'static>>;

const W: usize = 160;
const H: usize = 128;

static DISPLAY_BUF: ConstStaticCell<[u8; 512]> = ConstStaticCell::new([0; _]);
pub type FrameBuffer = Framebuffer<
    Rgb565,
    RawU16,
    BigEndian,
    W,
    H,
    { buffer_size::<Rgb565>(W, H) },
>;

static FRAME_BUF: ConstStaticCell<FrameBuffer> =
    ConstStaticCell::new(FrameBuffer::new());

pub struct SpiPins {
    pub spi2: SPI2<'static>,
    pub sck: AnyPin<'static>,
    pub mosi: AnyPin<'static>,
    pub cs: AnyPin<'static>,
    pub dc: AnyPin<'static>,
    pub rst: AnyPin<'static>,
}

pub struct DisplayImpl {
    display: ST7735sDisplay,
    buf: &'static mut FrameBuffer,
}

impl DisplayImpl {
    pub fn new(pins: SpiPins) -> Self {
        let spi = Spi::new(
            pins.spi2,
            SpiConfig::default().with_frequency(Rate::from_mhz(60)),
        )
        .expect("invalid SPI config")
        .with_sck(pins.sck)
        .with_mosi(pins.mosi);

        let output = OutputConfig::default();
        let cs = Output::new(pins.cs, Level::High, output);
        let dc = Output::new(pins.dc, Level::Low, output);
        let rst = Output::new(pins.rst, Level::High, output);

        let spi_device = ExclusiveDevice::new_no_delay(spi, cs)
            .expect("SPI device init failed");
        let buffer = DISPLAY_BUF.take();
        let interface = SpiInterface::new(spi_device, dc, buffer);

        let mut delay = Delay::new();
        let mut display = Builder::new(ST7735s, interface)
            .reset_pin(rst)
            .display_size(H as u16, W as u16)
            .orientation(Orientation::new().rotate(Rotation::Deg90))
            .display_offset(2, 1)
            .init(&mut delay)
            .expect("display init failed");

        display
            .clear(Rgb565::BLACK)
            .expect("clearing display failed");

        let buf = FRAME_BUF.take();

        Self { display, buf }
    }
}

impl Display for DisplayImpl {
    type FrameBuffer = FrameBuffer;

    fn flush(&mut self) {
        _ = self.buf.as_image().draw(&mut self.display);
        self.buf.clear(Rgb565::BLACK);
    }

    fn buf(&mut self) -> &mut Self::FrameBuffer {
        self.buf
    }
}
