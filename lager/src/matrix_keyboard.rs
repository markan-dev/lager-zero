use embedded_hal::digital::{InputPin, OutputPin};
use lager_core::{InputEvent, Keyboard};

pub struct MatrixKeyboard<R, C, const X: usize, const Y: usize> {
    row_pins: [R; Y],
    col_pins: [C; X],
    key_states: [[bool; X]; Y],
}

impl<R, C, const X: usize, const Y: usize> MatrixKeyboard<R, C, X, Y>
where
    R: OutputPin,
    C: InputPin,
{
    pub const fn new(row_pins: [R; Y], col_pins: [C; X]) -> Self {
        Self {
            row_pins,
            col_pins,
            key_states: [[false; _]; _],
        }
    }

    fn scan_row(&mut self, y: usize) -> Option<InputEvent<(usize, usize)>> {
        let row = &mut self.row_pins[y];
        let _ = row.set_low();

        let columns = self.col_pins.iter_mut().zip(&mut self.key_states[y]);
        let event = columns.enumerate().find_map(|(x, (col, is_pressed))| {
            let was_pressed = *is_pressed;
            *is_pressed = col.is_low().unwrap_or_default();

            match (was_pressed, *is_pressed) {
                (false, true) => Some(InputEvent::Pressed((x, y))),
                (true, false) => Some(InputEvent::Released((x, y))),
                _ => None,
            }
        });

        let _ = row.set_high();
        event
    }
}

impl<R, C, const X: usize, const Y: usize> Keyboard
    for MatrixKeyboard<R, C, X, Y>
where
    R: OutputPin,
    C: InputPin,
{
    type Key = (usize, usize);

    fn poll_event(&mut self) -> Option<InputEvent<Self::Key>> {
        (0..Y).find_map(|y| self.scan_row(y))
    }
}
