use core::marker::PhantomData;

use embedded_hal::digital::InputPin;
use lager_core::ModuleDetector;
use strum::IntoEnumIterator;

pub struct ButtonModuleDetector<I, ID> {
    input_pin: I,
    was_high: bool,
    current_module: usize,
    phantom: PhantomData<ID>,
}

impl<I, ID> ButtonModuleDetector<I, ID> {
    pub const fn new(input_pin: I) -> Self {
        Self {
            input_pin,
            was_high: false,
            current_module: 0,
            phantom: PhantomData,
        }
    }
}

impl<I, ID> ModuleDetector for ButtonModuleDetector<I, ID>
where
    I: InputPin,
    ID: IntoEnumIterator + Default,
{
    type Id = ID;

    fn detect(&mut self) -> Self::Id {
        let is_high = self.input_pin.is_high().unwrap_or_default();
        if is_high && !self.was_high {
            self.current_module =
                (self.current_module + 1) % ID::iter().count();
        }
        self.was_high = is_high;
        ID::iter().nth(self.current_module).unwrap_or_default()
    }
}
