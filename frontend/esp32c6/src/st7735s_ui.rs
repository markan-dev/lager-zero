use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::FONT_8X13_BOLD;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyleBuilder, Rectangle};
use embedded_graphics::text::Text;
use embedded_layout::prelude::*;
use lager::core::{Display, Ui, Widget};

pub struct ST7735sUi<D> {
    display: D,
}

impl<D> ST7735sUi<D> {
    #[must_use]
    pub const fn new(display: D) -> Self {
        Self { display }
    }
}

impl<D, FB> ST7735sUi<D>
where
    D: Display<FrameBuffer = FB>,
    FB: DrawTarget<Color = Rgb565, Error = !>,
{
    fn draw_widget(&mut self, widget: &Widget) {
        let buf = self.display.buf();
        match widget {
            Widget::Title(text) => {
                let text_style =
                    MonoTextStyle::new(&FONT_8X13_BOLD, Rgb565::BLACK);

                let banner_height = 20;
                let banner = Rectangle::new(
                    Point::zero(),
                    Size::new(buf.bounding_box().size.width, banner_height),
                )
                .into_styled(
                    PrimitiveStyleBuilder::new()
                        .fill_color(Rgb565::YELLOW)
                        .stroke_color(Rgb565::BLACK)
                        .stroke_width(1)
                        .build(),
                );

                let _ = banner.draw(buf);
                let _ = Text::new(text, Point::zero(), text_style)
                    .align_to(&banner, horizontal::Center, vertical::Center)
                    .draw(buf);
            }
            Widget::List {
                pos,
                items,
                selected,
            } => {
                if items.is_empty() {
                    return;
                }

                let normal_style =
                    MonoTextStyle::new(&FONT_8X13_BOLD, Rgb565::BLACK);
                let selected_style =
                    MonoTextStyle::new(&FONT_8X13_BOLD, Rgb565::WHITE);

                let item_height = 18;
                let item_width = buf
                    .bounding_box()
                    .size
                    .width
                    .saturating_sub(pos.x.max(0) as u32 * 2);

                let mut current_y = pos.y;
                for (idx, item) in items.iter().enumerate() {
                    let is_selected = idx == *selected;
                    let row_rect = Rectangle::new(
                        Point::new(pos.x, current_y),
                        Size::new(item_width, item_height),
                    );

                    if is_selected {
                        let _ = row_rect
                            .into_styled(
                                PrimitiveStyleBuilder::new()
                                    .fill_color(Rgb565::BLUE)
                                    .build(),
                            )
                            .draw(buf);
                    }

                    let style = if is_selected {
                        selected_style
                    } else {
                        normal_style
                    };

                    Text::new(item, Point::zero(), style)
                        .align_to(&row_rect, horizontal::Left, vertical::Center)
                        .translate(Point::new(4, 0))
                        .draw(buf);

                    current_y += item_height as i32 + 2;
                }
            }
        }
    }
}

impl<D, FB> Ui for ST7735sUi<D>
where
    D: Display<FrameBuffer = FB>,
    FB: DrawTarget<Color = Rgb565, Error = !>,
{
    type Widget<'a> = Widget<'a>;

    fn render(&mut self, widgets: &[Self::Widget<'_>]) {
        let buf = self.display.buf();
        let bounds = buf.bounding_box();
        buf.fill_solid(&bounds, Rgb565::WHITE);
        for widget in widgets {
            self.draw_widget(widget);
        }
        self.display.flush();
    }
}
