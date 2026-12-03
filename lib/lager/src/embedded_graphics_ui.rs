use lager_core::{Display, Ui, Widget};

pub struct EmbeddedUi<D, CP> {
    display: D,
    palette: CP,
}

impl<D, CP> EmbeddedUi<D, CP> {
    #[must_use]
    pub const fn new(display: D, palette: CP) -> Self {
        Self { display, palette }
    }
}

impl<D, FB, CP> Ui for EmbeddedUi<D, CP>
where
    D: Display<FrameBuffer = FB>,
{
    type ColorPalette = CP;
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
