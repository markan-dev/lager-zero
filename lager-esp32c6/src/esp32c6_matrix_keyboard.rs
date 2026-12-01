use esp_hal::gpio::{
    AnyPin,
    Input,
    InputConfig,
    Level,
    Output,
    OutputConfig,
    Pull,
};
use lager::{Key, KeyMap, MatrixKeyboard};

pub fn init_keyboard<'a, const X: usize, const Y: usize>(
    row_pins: [AnyPin<'a>; Y],
    col_pins: [AnyPin<'a>; X],
    keymap: KeyMap<Key>,
) -> MatrixKeyboard<Output<'a>, Input<'a>, Key, X, Y> {
    let out_cfg = OutputConfig::default();
    let in_cfg = InputConfig::default().with_pull(Pull::Up);

    MatrixKeyboard::new(
        row_pins.map(|p| Output::new(p, Level::High, out_cfg)),
        col_pins.map(|p| Input::new(p, in_cfg)),
        keymap,
    )
}
