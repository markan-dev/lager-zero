use core::convert::Infallible;
use core::time::Duration;

use embedded_graphics::prelude::*;
use embedded_hal::digital::OutputPin;
use enum_iterator::Sequence;
use heapless::Vec;
use lager_core::{InputEvent, MAX_WIDGET_COUNT, Storage, Widget, Window};
use strum::{AsRefStr, EnumCount};

use crate::widgets::{
    InteractiveWidget,
    SelectEvent,
    SelectWidget,
    TitleWidget,
};
use crate::windows::WindowId;
use crate::{ColorPalette, Key};

#[derive(Clone, Copy, Sequence, AsRefStr, PartialEq, Eq, EnumCount)]
#[strum(serialize_all = "UPPERCASE")]
pub enum LedId {
    Green,
    Yellow,
    Red,
}

pub struct Led<O> {
    pin: O,
    is_on: bool,
}

pub struct LedWindowUi {
    title: TitleWidget,
    leds: SelectWidget<LedId>,
}

pub struct LedWindow<O> {
    ui: LedWindowUi,
    leds: [Led<O>; LedId::COUNT],
}

impl<O> LedWindow<O> {
    #[must_use]
    pub fn new(led_pins: [O; LedId::COUNT]) -> Self {
        let ui = LedWindowUi {
            title: TitleWidget::new("Led Module", 20),
            leds: SelectWidget::new(Point::new(5, 25), 5),
        };
        let leds = led_pins.map(|pin| Led { pin, is_on: false });
        Self { ui, leds }
    }
}

impl<FB, C, O> Window<FB, ColorPalette<C>> for LedWindow<O>
where
    FB: DrawTarget<Color = C, Error = Infallible>,
    C: PixelColor,
    O: OutputPin,
{
    type Id = WindowId;
    type Key = Key;

    fn open(&mut self, _storage: &mut dyn Storage) {
        for led in &mut self.leds {
            if led.is_on {
                let _ = led.pin.set_high();
            }
        }
    }

    fn input(&mut self, event: InputEvent<Key>) -> Option<Self::Id> {
        if let Some(SelectEvent::Selected(led_id)) = self.ui.leds.input(event) {
            let led = &mut self.leds[led_id as usize];
            led.is_on = !led.is_on;
            let _ = led.pin.set_state(led.is_on.into());
        }
        if matches!(event, InputEvent::Pressed(Key::Back)) {
            return Some(WindowId::Home);
        }
        None
    }

    fn process(&mut self, _delta: Duration) {}

    fn render(
        &self,
    ) -> Vec<&dyn Widget<FB, ColorPalette<C>>, MAX_WIDGET_COUNT> {
        Vec::from_array([&self.ui.title, &self.ui.leds])
    }

    fn close(&mut self, _storage: &mut dyn Storage) {
        for led in &mut self.leds {
            let _ = led.pin.set_low();
        }
    }
}
