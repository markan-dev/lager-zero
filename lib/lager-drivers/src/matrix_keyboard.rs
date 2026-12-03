use embedded_hal::digital::{InputPin, OutputPin};
use lager_core::{InputEvent, Keyboard};

pub type KeyMap<K> = fn((usize, usize)) -> Option<K>;

pub struct MatrixKeyboard<R, C, K, const X: usize, const Y: usize> {
    row_pins: [R; Y],
    col_pins: [C; X],
    key_states: [[bool; X]; Y],
    keymap: KeyMap<K>,
}

impl<R, C, K, const X: usize, const Y: usize> MatrixKeyboard<R, C, K, X, Y>
where
    R: OutputPin,
    C: InputPin,
{
    pub const fn new(
        row_pins: [R; Y],
        col_pins: [C; X],
        keymap: KeyMap<K>,
    ) -> Self {
        Self {
            row_pins,
            col_pins,
            key_states: [[false; X]; Y],
            keymap,
        }
    }

    fn scan_row(&mut self, y: usize) -> Option<InputEvent<K>> {
        let row = &mut self.row_pins[y];
        let _ = row.set_high();

        let columns = self.col_pins.iter_mut().zip(&mut self.key_states[y]);
        let event = columns.enumerate().find_map(|(x, (col, is_pressed))| {
            let was_pressed = *is_pressed;
            *is_pressed = col.is_high().unwrap_or_default();

            let key = (self.keymap)((x, y))?;
            match (was_pressed, *is_pressed) {
                (false, true) => Some(InputEvent::Pressed(key)),
                (true, false) => Some(InputEvent::Released(key)),
                _ => None,
            }
        });

        let _ = row.set_low();
        event
    }
}

impl<R, C, K, const X: usize, const Y: usize> Keyboard
    for MatrixKeyboard<R, C, K, X, Y>
where
    R: OutputPin,
    C: InputPin,
{
    type Key = K;

    fn poll_event(&mut self) -> Option<InputEvent<Self::Key>> {
        (0..Y).find_map(|y| self.scan_row(y))
    }
}
