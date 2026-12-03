use crate::Widget;

pub trait Ui {
    type ColorPalette;
    type FrameBuffer;

    fn render(
        &mut self,
        widgets: &[&dyn Widget<Self::FrameBuffer, Self::ColorPalette>],
    );
}
