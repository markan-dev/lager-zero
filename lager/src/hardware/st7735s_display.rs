use embedded_graphics::pixelcolor::{Rgb565, RgbColor};
use embedded_graphics_framebuf::FrameBuf;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use embedded_hal::spi::SpiDevice;
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use mipidsi::Builder;
use mipidsi::interface::SpiInterface;
use mipidsi::models::ST7735s;
use mipidsi::options::{Orientation, Rotation};
use static_cell::ConstStaticCell;

use crate::Display;
use crate::drivers::SpiDisplay;

const X: usize = 160;
const Y: usize = 128;

static DISPLAY_BUF: ConstStaticCell<[u8; 512]> = ConstStaticCell::new([0; _]);
static FRAME_BUF: ConstStaticCell<[Rgb565; X * Y]> =
    ConstStaticCell::new([Rgb565::BLACK; _]);

pub type FrameBuffer = FrameBuf<Rgb565, &'static mut [Rgb565; X * Y]>;

pub type St7735sDisplay<SPI, O, RST> = SpiDisplay<
    SpiInterface<'static, ExclusiveDevice<SPI, O, NoDelay>, O>,
    ST7735s,
    RST,
    { X * Y },
>;

pub fn init_st7735s_display<SPI, O, D>(
    spi_device: SPI,
    reset_pin: O,
    dc_pin: O,
    mut delay: D,
    background_color: Rgb565,
) -> impl Display<FrameBuffer = FrameBuffer>
where
    SPI: SpiDevice,
    O: OutputPin,
    D: DelayNs,
{
    let interface = SpiInterface::new(spi_device, dc_pin, DISPLAY_BUF.take());

    let display = Builder::new(ST7735s, interface)
        .reset_pin(reset_pin)
        .display_size(Y as u16, X as u16)
        .orientation(Orientation::new().rotate(Rotation::Deg90))
        .display_offset(2, 1)
        .init(&mut delay)
        .unwrap();

    let frame_buf = FrameBuf::new(FRAME_BUF.take(), X, Y);

    SpiDisplay::new(display, frame_buf, background_color)
}
