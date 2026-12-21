use core::convert::Infallible;

use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::FONT_8X13_BOLD;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyleBuilder, Rectangle};
use embedded_graphics::text::Text;
use embedded_layout::prelude::*;
use lager_core::Widget;

use crate::ColorPalette;

pub struct TitleWidget {
    title: &'static str,
    height: u32,
}

impl TitleWidget {
    #[must_use]
    pub const fn new(title: &'static str, height: u32) -> Self {
        Self { title, height }
    }

    pub const fn set(&mut self, title: &'static str) {
        self.title = title;
    }
}

impl<FB, C> Widget<FB, ColorPalette<C>> for TitleWidget
where
    FB: DrawTarget<Color = C, Error = Infallible>,
    C: PixelColor,
{
    fn render(&self, buf: &mut FB, palette: &ColorPalette<C>) {
        let text_style =
            MonoTextStyle::new(&FONT_8X13_BOLD, palette.foreground);

        let banner = Rectangle::new(
            Point::zero(),
            Size::new(buf.bounding_box().size.width, self.height),
        )
        .into_styled(
            PrimitiveStyleBuilder::new()
                .fill_color(palette.secondary)
                .stroke_color(palette.border)
                .stroke_width(1)
                .build(),
        );

        banner.draw(buf);
        Text::new(self.title, Point::zero(), text_style)
            .align_to(&banner, horizontal::Center, vertical::Center)
            .draw(buf);
    }
}
