use esp_hal::gpio::{
    AnyPin,
    Input,
    InputConfig,
    Level,
    Output,
    OutputConfig,
    Pull,
};
use lager::MatrixKeyboard;
use lager::core::{InputEvent, Key, Keyboard};

type KeyMap = fn((usize, usize)) -> Option<Key>;

pub struct Esp32c6Keyboard<'a, const X: usize, const Y: usize> {
    keyboard:MatrixKeyboard<Output<'a>, Input<'a>, X, Y>,
    keymap: KeyMap,
}

impl<'a, const X: usize, const Y: usize> Esp32c6Keyboard<'a, X, Y> {
    pub fn new(
        row_pins: [AnyPin<'a>; Y],
        col_pins: [AnyPin<'a>; X],
        keymap: KeyMap,
    ) -> Self {
        let out_cfg = OutputConfig::default();
        let in_cfg = InputConfig::default().with_pull(Pull::Up);

        let row_pins =
            row_pins.map(|pin| Output::new(pin, Level::High, out_cfg));
        let col_pins = col_pins.map(|pin| Input::new(pin, in_cfg));

        let keyboard = MatrixKeyboard::new(row_pins, col_pins);

        Self { keyboard, keymap }
    }
}

impl<const X: usize, const Y: usize> Keyboard for Esp32c6Keyboard<'_, X, Y> {
    type Key = Key;

    fn poll_event(&mut self) -> Option<InputEvent<Self::Key>> {
        self.keyboard
            .poll_event()
            .map(|event| event.map_key(self.keymap))?
    }
}
