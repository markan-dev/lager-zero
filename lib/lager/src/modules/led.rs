use core::time::Duration;

use embedded_graphics::prelude::*;
use embedded_hal::digital::{OutputPin, PinState};
use heapless::Vec;
use lager_core::{InputEvent, MAX_WIDGET_COUNT, Module, Storage, Widget};

use crate::widgets::{ListWidget, TitleWidget};
use crate::{ColorPalette, Key};

const LED_COUNT: usize = 3;
const LED_NAMES: [&str; LED_COUNT] = ["GREEN", "YELLOW", "RED"];

pub struct LedModuleUi {
    title: TitleWidget,
    leds: ListWidget<3, 8>,
}

pub struct LedModule<O> {
    ui: LedModuleUi,
    led_pins: [O; LED_COUNT],
}

impl<O> LedModule<O> {
    #[must_use]
    pub fn new(led_pins: [O; LED_COUNT]) -> Self {
        let ui = LedModuleUi {
            title: TitleWidget::new("Led Module", 20),
            leds: ListWidget::new(
                &LED_NAMES,
                Some(&["OFF"; 3]),
                Point::new(5, 25),
                5,
                0,
            ),
        };
        Self { ui, led_pins }
    }
}

impl<FB, C, O> Module<FB, ColorPalette<C>> for LedModule<O>
where
    FB: DrawTarget<Color = C, Error = !>,
    C: PixelColor,
    O: OutputPin,
{
    type Key = Key;

    fn mount(&mut self, _storage: &mut dyn Storage) {
        for (label, pin) in self.ui.leds.labels().zip(&mut self.led_pins) {
            if label == "ON" {
                let _ = pin.set_high();
            }
        }
    }

    fn input(&mut self, event: InputEvent<Key>) {
        let was_active = self.ui.leds.active();
        self.ui.leds.input(event);
        if self.ui.leds.active() && !was_active {
            let hovered = self.ui.leds.hovered();
            let (label, state) =
                if self.ui.leds.label(hovered).unwrap() == "OFF" {
                    ("ON", PinState::High)
                } else {
                    ("OFF", PinState::Low)
                };
            self.ui.leds.set_label(hovered, label);
            let _ = self.led_pins[hovered].set_state(state);
        }
    }

    fn process(&mut self, _delta: Duration) {}

    fn render(
        &self,
    ) -> Vec<&dyn Widget<FB, ColorPalette<C>>, MAX_WIDGET_COUNT> {
        Vec::from_array([&self.ui.title, &self.ui.leds])
    }

    fn unmount(&mut self, _storage: &mut dyn Storage) {
        for pin in &mut self.led_pins {
            let _ = pin.set_low();
        }
    }
}
