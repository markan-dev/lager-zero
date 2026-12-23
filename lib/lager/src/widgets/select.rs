use core::convert::Infallible;
use core::marker::PhantomData;

use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::FONT_8X13_BOLD;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyleBuilder, Rectangle};
use embedded_graphics::text::Text;
use embedded_layout::prelude::*;
use enum_iterator::{Sequence, next_cycle, previous_cycle};
use lager_core::{InputEvent, Widget};

use crate::widgets::InteractiveWidget;
use crate::{ColorPalette, Key};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectEvent<O> {
    Selected(O),
    Hovered(O),
}

pub struct SelectWidget<O> {
    pos: Point,
    gap: u32,
    is_active: bool,
    hovered: O,
    _options: PhantomData<O>,
}

impl<O> SelectWidget<O>
where
    O: Sequence,
{
    #[must_use]
    pub fn new(pos: Point, gap: u32) -> Self {
        Self {
            pos,
            gap,
            hovered: O::first().unwrap(),
            is_active: false,
            _options: PhantomData,
        }
    }
}

impl<O> InteractiveWidget for SelectWidget<O>
where
    O: Sequence + PartialEq + Copy,
{
    type Event = SelectEvent<O>;

    fn input(&mut self, event: InputEvent<Key>) -> Option<Self::Event> {
        match event {
            InputEvent::Pressed(Key::Up) => {
                self.hovered = previous_cycle(&self.hovered);
                return Some(SelectEvent::Hovered(self.hovered));
            }
            InputEvent::Pressed(Key::Down) => {
                self.hovered = next_cycle(&self.hovered);
                return Some(SelectEvent::Hovered(self.hovered));
            }
            InputEvent::Pressed(Key::Ok) => {
                self.is_active = true;
                return Some(SelectEvent::Selected(self.hovered));
            }
            InputEvent::Released(_) => self.is_active = false,
            InputEvent::Pressed(_) => {}
        }
        None
    }
}

impl<FB, C, O> Widget<FB, ColorPalette<C>> for SelectWidget<O>
where
    FB: DrawTarget<Color = C, Error = Infallible>,
    C: PixelColor,
    O: Sequence + AsRef<str> + Eq,
{
    fn render(&self, buf: &mut FB, palette: &ColorPalette<C>) {
        let item_height = 18;
        let item_width = buf
            .bounding_box()
            .size
            .width
            .saturating_sub(self.pos.x.max(0) as u32 * 2);

        let mut current_y = self.pos.y;
        for option in enum_iterator::all::<O>() {
            let is_selected = option == self.hovered;

            let (fill_color, stroke_color, fg_color) =
                match (is_selected, self.is_active) {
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

            Text::new(option.as_ref(), Point::zero(), style)
                .align_to(&row_rect, horizontal::Left, vertical::Center)
                .translate(Point::new(self.gap as i32, 0))
                .draw(buf);

            current_y += (item_height + self.gap) as i32;
        }
    }
}
