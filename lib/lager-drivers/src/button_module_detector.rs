use core::marker::PhantomData;

use embedded_hal::digital::InputPin;
use lager_core::ModuleDetector;
use strum::IntoEnumIterator;

pub struct ButtonModuleDetector<I, ID> {
    input_pin: I,
    was_low: bool,
    current_module: usize,
    _id: PhantomData<ID>,
}

impl<I, ID> ButtonModuleDetector<I, ID> {
    pub const fn new(input_pin: I) -> Self {
        Self {
            input_pin,
            was_low: false,
            current_module: 0,
            _id: PhantomData,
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
        let is_low = self.input_pin.is_low().unwrap_or(false);
        if is_low && !self.was_low {
            let count = ID::iter().count();
            self.current_module = (self.current_module + 1) % count;
        }
        self.was_low = is_low;
        ID::iter().nth(self.current_module).unwrap_or_default()
    }
}
