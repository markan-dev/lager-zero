use core::convert::Infallible;

use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::FONT_8X13_BOLD;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyleBuilder, Rectangle};
use embedded_graphics::text::Text;
use embedded_layout::prelude::*;
use heapless::{String, Vec};
use lager_core::{InputEvent, Widget};

use crate::widgets::InteractiveWidget;
use crate::{ColorPalette, Key};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListEvent {
    Selected(usize),
}

pub struct ListWidget<const N: usize, const CAP: usize> {
    items: Vec<String<CAP>, N>,
    labels: Vec<String<CAP>, N>,
    pos: Point,
    gap: u32,
    hovered: usize,
    active: bool,
}

impl<const N: usize, const CAP: usize> ListWidget<N, CAP> {
    #[must_use]
    pub fn new(
        items: &[&str],
        labels: Option<&[&str]>,
        pos: Point,
        gap: u32,
        hovered: usize,
    ) -> Self {
        let items = items
            .iter()
            .copied()
            .map(String::try_from)
            .map(Result::unwrap_or_default)
            .collect();
        let labels = labels
            .unwrap_or_default()
            .iter()
            .copied()
            .map(String::try_from)
            .map(Result::unwrap_or_default)
            .collect();
        Self {
            items,
            labels,
            pos,
            gap,
            hovered,
            active: false,
        }
    }

    #[must_use]
    pub const fn active(&self) -> bool {
        self.active
    }

    #[must_use]
    pub const fn hovered(&self) -> usize {
        self.hovered
    }

    pub fn items(&self) -> impl Iterator<Item = &str> {
        self.items.iter().map(String::as_str)
    }

    pub fn labels(&self) -> impl Iterator<Item = &str> {
        self.labels.iter().map(String::as_str)
    }

    pub fn set_item(&mut self, index: usize, value: &str) {
        if let Some(item) = self.items.get_mut(index) {
            *item = value.try_into().unwrap_or_default();
        }
    }

    pub fn set_label(&mut self, index: usize, value: &str) {
        if let Some(label) = self.labels.get_mut(index) {
            *label = value.try_into().unwrap_or_default();
        }
    }

    pub fn item(&mut self, index: usize) -> Option<&str> {
        self.items.get(index).map(String::as_str)
    }

    pub fn label(&mut self, index: usize) -> Option<&str> {
        self.labels.get(index).map(String::as_str)
    }
}

impl<const N: usize, const CAP: usize> InteractiveWidget
    for ListWidget<N, CAP>
{
    type Event = ListEvent;

    fn input(&mut self, event: InputEvent<Key>) -> Option<ListEvent> {
        let len = self.items.len();
        match event {
            InputEvent::Pressed(Key::Up) if len > 0 => {
                self.hovered = (self.hovered + len - 1) % len;
            }
            InputEvent::Pressed(Key::Down) if len > 0 => {
                self.hovered = (self.hovered + 1) % len;
            }
            InputEvent::Pressed(Key::Ok) if len > 0 => {
                self.active = true;
                return Some(ListEvent::Selected(self.hovered));
            }
            InputEvent::Released(_) => self.active = false,
            InputEvent::Pressed(_) => {}
        }
        None
    }
}

impl<FB, C, const N: usize, const CAP: usize> Widget<FB, ColorPalette<C>>
    for ListWidget<N, CAP>
where
    FB: DrawTarget<Color = C, Error = Infallible>,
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
        for (i, item) in self.items.iter().enumerate() {
            let is_selected = i == self.hovered;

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
                .translate(Point::new(self.gap as i32, 0))
                .draw(buf);

            if let Some(label) = self.labels.get(i) {
                Text::new(label, Point::zero(), style)
                    .align_to(&row_rect, horizontal::Right, vertical::Center)
                    .translate(Point::new(-(self.gap as i32), 0))
                    .draw(buf);
            }

            current_y += (item_height + self.gap) as i32;
        }
    }
}
