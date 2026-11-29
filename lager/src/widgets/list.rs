use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::FONT_8X13_BOLD;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyleBuilder, Rectangle};
use embedded_graphics::text::Text;
use embedded_layout::prelude::*;
use lager_core::{InputEvent, Widget};

use crate::{ColorPalette, Key};

pub struct ListWidget {
    items: &'static [&'static str],
    pos: Point,
    gap: u32,
    hovered: usize,
    active: bool,
}

impl ListWidget {
    #[must_use]
    pub const fn new(
        items: &'static [&'static str],
        pos: Point,
        gap: u32,
        hovered: usize,
    ) -> Self {
        Self {
            items,
            pos,
            gap,
            hovered,
            active: false,
        }
    }

    pub const fn input(&mut self, event: InputEvent<Key>) {
        let len = self.items.len();
        match event {
            InputEvent::Pressed(Key::Up) => {
                self.hovered = (self.hovered + len - 1) % len;
            }
            InputEvent::Pressed(Key::Down) if !self.items.is_empty() => {
                self.hovered = (self.hovered + 1) % len;
            }
            InputEvent::Pressed(Key::Ok) => self.active = true,
            InputEvent::Pressed(_) => {}
            InputEvent::Released(_) => self.active = false,
        }
    }
}

impl<FB, C> Widget<FB, ColorPalette<C>> for ListWidget
where
    FB: DrawTarget<Color = C, Error = !>,
    C: PixelColor,
{
    fn render(&self, buf: &mut FB, palette: &ColorPalette<C>) {
        if self.items.is_empty() {
            return;
        }

        let item_height = 18;
        let item_width = buf
            .bounding_box()
            .size
            .width
            .saturating_sub(self.pos.x.max(0) as u32 * 2);

        let mut current_y = self.pos.y;
        for (idx, item) in self.items.iter().enumerate() {
            let is_selected = idx == self.hovered;

            let (fill_color, stroke_color, fg_color) =
                match (is_selected, self.active) {
                    (true, true) => {
                        (palette.primary, palette.secondary, palette.secondary)
                    }
                    (true, false) => {
                        (palette.primary, palette.border, palette.background)
                    }
                    _ => (palette.secondary, palette.muted, palette.foreground),
                };

            let row_rect = Rectangle::new(
                Point::new(self.pos.x, current_y),
                Size::new(item_width, item_height),
            );

            let style = PrimitiveStyleBuilder::new()
                .fill_color(fill_color)
                .stroke_width(1)
                .stroke_color(stroke_color)
                .build();
            row_rect.into_styled(style).draw(buf);

            let style = MonoTextStyle::new(&FONT_8X13_BOLD, fg_color);

            Text::new(item, Point::zero(), style)
                .align_to(&row_rect, horizontal::Left, vertical::Center)
                .translate(Point::new(4, 0))
                .draw(buf);

            current_y += (item_height + self.gap) as i32;
        }
    }
}
