use embedded_graphics::prelude::*;
use lager_core::{Display, Ui, Widget};

use crate::ColorPalette;

pub struct EmbeddedGraphicsUi<D, C>
where
    C: PixelColor,
{
    display: D,
    palette: ColorPalette<C>,
}

impl<D, C> EmbeddedGraphicsUi<D, C>
where
    C: PixelColor,
{
    #[must_use]
    pub const fn new(display: D, palette: ColorPalette<C>) -> Self {
        Self { display, palette }
    }
}

impl<D, FB, C> Ui for EmbeddedGraphicsUi<D, C>
where
    C: PixelColor,
    D: Display<FrameBuffer = FB>,
{
    type ColorPalette = ColorPalette<C>;
    type FrameBuffer = FB;

    fn render(
        &mut self,
        widgets: &[&dyn Widget<Self::FrameBuffer, Self::ColorPalette>],
    ) {
        let buf = self.display.buf();
        for widget in widgets {
            widget.render(buf, &self.palette);
        }
        self.display.flush();
    }
}
