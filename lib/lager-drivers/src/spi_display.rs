use embedded_graphics::prelude::*;
use embedded_graphics_framebuf::FrameBuf;
use embedded_hal::digital::OutputPin;
use lager_core::Display;
use mipidsi::Display as MipidsiDisplay;
use mipidsi::interface::{Interface, InterfacePixelFormat};
use mipidsi::models::Model;

pub struct SpiDisplay<DI, M, RST, const N: usize>
where
    DI: Interface,
    M: Model,
    M::ColorFormat: InterfacePixelFormat<DI::Word> + 'static,
    RST: OutputPin,
{
    display: MipidsiDisplay<DI, M, RST>,
    frame_buf: FrameBuf<M::ColorFormat, &'static mut [M::ColorFormat; N]>,
    background_color: M::ColorFormat,
}

impl<DI, M, RST, const N: usize> SpiDisplay<DI, M, RST, N>
where
    DI: Interface,
    M: Model,
    M::ColorFormat: InterfacePixelFormat<DI::Word>,
    RST: OutputPin,
{
    pub const fn new(
        display: MipidsiDisplay<DI, M, RST>,
        frame_buf: FrameBuf<M::ColorFormat, &'static mut [M::ColorFormat; N]>,
        background_color: M::ColorFormat,
    ) -> Self {
        Self {
            display,
            frame_buf,
            background_color,
        }
    }
}

impl<DI, M, RST, const N: usize> Display for SpiDisplay<DI, M, RST, N>
where
    DI: Interface,
    M: Model,
    RST: OutputPin,
    M::ColorFormat: InterfacePixelFormat<DI::Word>,
{
    type FrameBuffer =
        FrameBuf<M::ColorFormat, &'static mut [M::ColorFormat; N]>;

    fn flush(&mut self) {
        let area = self.frame_buf.bounding_box();
        let _ = self
            .display
            .fill_contiguous(&area, self.frame_buf.data.iter().copied());
        self.frame_buf.clear(self.background_color);
    }

    fn buf(&mut self) -> &mut Self::FrameBuffer {
        &mut self.frame_buf
    }
}
