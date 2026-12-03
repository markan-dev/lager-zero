use lager_core::{Display, Ui, Widget};

pub struct EmbeddedGraphicsUi<D, CP> {
    display: D,
    palette: CP,
}

impl<D, CP> EmbeddedGraphicsUi<D, CP> {
    #[must_use]
    pub const fn new(display: D, palette: CP) -> Self {
        Self { display, palette }
    }
}

impl<D, FB, CP> Ui for EmbeddedGraphicsUi<D, CP>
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
