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
use lager::core::Display;
use mipidsi::interface::SpiInterface;
use mipidsi::models::ST7735s;
use mipidsi::options::{Orientation, Rotation};
use mipidsi::{Builder, Display as MipidsiDisplay};
use static_cell::ConstStaticCell;

type DisplaySpi =
    ExclusiveDevice<Spi<'static, Blocking>, Output<'static>, NoDelay>;
type DisplayInterface = SpiInterface<'static, DisplaySpi, Output<'static>>;
type RawDisplay = MipidsiDisplay<DisplayInterface, ST7735s, Output<'static>>;

const X: usize = 160;
const Y: usize = 128;

static DISPLAY_BUF: ConstStaticCell<[u8; 512]> = ConstStaticCell::new([0; _]);
pub type FrameBuffer = Framebuffer<
    Rgb565,
    RawU16,
    BigEndian,
    X,
    Y,
    { buffer_size::<Rgb565>(X, Y) },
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

pub struct ST7735sDisplay {
    display: RawDisplay,
    buf: &'static mut FrameBuffer,
    background_color: Rgb565,
}

impl ST7735sDisplay {
    pub fn new(pins: SpiPins, background_color: Rgb565) -> Self {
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
        let buffer = DISPLAY_BUF.take();
        let interface = SpiInterface::new(spi_device, dc, buffer);

        let mut delay = Delay::new();
        let display = Builder::new(ST7735s, interface)
            .reset_pin(rst)
            .display_size(Y as u16, X as u16)
            .orientation(Orientation::new().rotate(Rotation::Deg90))
            .display_offset(2, 1)
            .init(&mut delay)
            .unwrap();

        let buf = FRAME_BUF.take();

        Self {
            display,
            buf,
            background_color,
        }
    }
}

impl Display for ST7735sDisplay {
    type FrameBuffer = FrameBuffer;

    fn flush(&mut self) {
        _ = self.buf.as_image().draw(&mut self.display);
        self.buf.clear(self.background_color);
    }

    fn buf(&mut self) -> &mut Self::FrameBuffer {
        self.buf
    }
}
