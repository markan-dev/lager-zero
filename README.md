# Lager Zero

> [!WARNING]
> This project is under development.

**Lager Zero** is a bare-metal, [Flipper Zero](https://flipper.net/)-like
multi-tool written in Rust for the **ESP32-S3**. Application logic and drivers
are kept separate from the board-specific firmware, so they can be reused on
other hardware.

## Contents

- [Project structure](#project-structure)
- [Hardware and wiring](#hardware-and-wiring)
- [Toolchain setup](#toolchain-setup)
- [Build and flash](#build-and-flash)
- [How it works](#how-it-works)
- [Using widgets](#using-widgets)
- [Creating widgets](#creating-widgets)
- [Creating interactive widgets](#creating-interactive-widgets)
- [Adding a window](#adding-a-window)
- [Roadmap](#roadmap)
- [License](#license)

## Project structure

```text
lager-zero/
├── lib/                      platform-independent no_std crates
│   ├── lager-core/           traits and the App main loop
│   ├── lager-drivers/        drivers built on embedded-hal
│   └── lager/                the application
│       └── src/
│           ├── widgets/      reusable UI widgets
│           └── windows/      screens of the application
└── firmware/
    └── lager-esp32s3/        pins, peripheral setup and entry point
```

- **`lager-core`** defines `Window`, `AppWindows`, `Widget`, `Ui`, `Display`,
  `Keyboard`, `Storage`, `Timer` and `App`.
- **`lager-drivers`** provides `SpiDisplay`, `MatrixKeyboard` and `SpiStorage`
  (a stub for now).
- **`lager`** provides the windows, widgets, `Key`, `ColorPalette`,
  `EmbeddedUi` and `DeltaTimer`.
- **`lager-esp32s3`** connects all of the above to the ESP32-S3.

```mermaid
flowchart LR
  esp[lager-esp32s3] --> lager
  esp --> drivers[lager-drivers]
  lager --> core[lager-core]
  drivers --> core
```

## Hardware and wiring

- ESP32-S3 development board
- 128×160 ST7735S TFT display, used in landscape (160×128)
- 3×3 button matrix (six of the nine positions are used)
- Three LEDs, each with a series resistor

Pins are assigned in `firmware/lager-esp32s3/src/main.rs`.

### Display

| ST7735S | ESP32-S3 |
|---------|----------|
| SCK     | GPIO 12  |
| MOSI    | GPIO 11  |
| CS      | GPIO 10  |
| DC      | GPIO 4   |
| RST     | GPIO 8   |

Connect power, ground and backlight as your display module requires.

### Button matrix

| Matrix line | ESP32-S3 | Direction               |
|-------------|----------|-------------------------|
| Row 1       | GPIO 15  | Output                  |
| Row 2       | GPIO 16  | Output                  |
| Row 3       | GPIO 17  | Output                  |
| Column 1    | GPIO 7   | Input, internal pull-down |
| Column 2    | GPIO 6   | Input, internal pull-down |
| Column 3    | GPIO 5   | Input, internal pull-down |

Each button connects one row to one column:

| Key     | Row | Column |
|---------|-----|--------|
| `Up`    | 1   | 2      |
| `Down`  | 3   | 2      |
| `Left`  | 2   | 1      |
| `Right` | 2   | 3      |
| `Ok`    | 2   | 2      |
| `Back`  | 1   | 3      |

The keymap is configured by the `keymap` function in
[`main.rs`](firmware/lager-esp32s3/src/main.rs).

### LEDs

| LED    | ESP32-S3 |
|--------|----------|
| Green  | GPIO 3   |
| Yellow | GPIO 46  |
| Red    | GPIO 9   |

The LEDs are active-high. GPIO 3 and GPIO 46 are strapping pins on the
ESP32-S3, so do not add external pull-ups to them.

## Toolchain setup

`lib/` uses the nightly pinned in its `rust-toolchain.toml`. `firmware/` uses
the `esp` toolchain, which espup installs.

### Option 1: Nix

```bash
cd firmware/lager-esp32s3   # or: cd lib
nix develop
```

### Option 2: Manual installation

Follow the official instructions for each tool:

- [rustup](https://rustup.rs/)
- [espup](https://github.com/esp-rs/espup)
- [espflash](https://github.com/esp-rs/espflash)

Install the same ESP32-S3 toolchain version as `flake.nix`:

```bash
espup install -t esp32s3 -v 1.98.0
```

On Linux and macOS, load its environment in every new terminal before building:

```bash
. $HOME/export-esp.sh
```

To load it automatically, add that line to `~/.bashrc`:

```bash
echo '. $HOME/export-esp.sh' >> ~/.bashrc
```

## Build and flash

Connect the board over USB, then:

```bash
cd firmware/lager-esp32s3
cargo run --release
```

This builds the firmware, flashes it and opens the serial monitor. Run it from
this directory, so that its toolchain and Cargo configuration are picked up.

`espflash_ports.toml` sets the serial port to `/dev/ttyACM0`. Change it if your
board appears elsewhere (`espflash list-ports` shows the options). If Linux
denies access to the port, add yourself to the `dialout` group (`uucp` on some
distributions) and log in again:

```bash
sudo usermod -a -G dialout $USER
```

To check the libraries on your computer:

```bash
cd lib
cargo test
```

There are no unit tests yet, so this only verifies that the crates compile.

## How it works

The app shows one **window** at a time. A window holds its own state and its
**widgets**. `App::run()` calls `App::step()` forever:

```mermaid
flowchart TD
  A[Measure time since last step] --> B[Poll one key event]
  B --> C[window.input]
  C --> D{Returned a new WindowId?}
  D -- yes --> E[close old window, open new one]
  D -- no --> F[window.process delta]
  E --> F
  F --> G[window.render returns widgets]
  G --> H[Draw widgets and flush the display]
```

A window implements this trait:

```rust
pub trait Window<FB, C> {
    type Key;
    type Id;

    fn open(&mut self, storage: &mut dyn Storage);
    fn input(&mut self, event: InputEvent<Self::Key>) -> Option<Self::Id>;
    fn process(&mut self, delta: Duration);
    fn render(&self) -> Vec<&dyn Widget<FB, C>, MAX_WIDGET_COUNT>;
    fn close(&mut self, storage: &mut dyn Storage);
}
```

- `open` runs when the window becomes active. For the first window
  (`WindowId::default()`, the home window) it runs at boot, inside `App::new`.
- `input` handles key events. Return `Some(id)` to switch windows.
- `process` runs on every step, for timers and animations.
- `render` returns up to 16 widgets, drawn in order.
- `close` runs when you leave the window. Switch hardware off here.

Windows are not destroyed when closed, so their fields keep their values.

Keys arrive as `InputEvent::Pressed(key)` or `InputEvent::Released(key)`, where
`key` is `Up`, `Down`, `Left`, `Right`, `Ok` or `Back`.

## Using widgets

A widget is anything that can draw itself:

```rust
pub trait Widget<FB, C> {
    fn render(&self, buf: &mut FB, palette: &C);
}
```

To use one, store it in your window, update it in `input` or `process`, and
return a reference to it from `render`. The screen is redrawn from scratch on
every step.

### TitleWidget

A full-width banner with centred text, drawn at the top of the screen.

```rust
let mut title = TitleWidget::new("My Window", 20); // text, height
title.set("New text");                             // &'static str only
```

### SelectWidget

A vertical menu built from an enum. `Up` and `Down` move the highlight
(wrapping around), and `Ok` selects.

```rust
use enum_iterator::Sequence;
use strum::AsRefStr;

#[derive(Clone, Copy, PartialEq, Eq, Sequence, AsRefStr)]
#[strum(serialize_all = "UPPERCASE")]
pub enum Color {
    Red,
    Blue,
}

// position, gap between rows
let mut colors: SelectWidget<Color> = SelectWidget::new(Point::new(5, 25), 5);

// in Window::input
match self.colors.input(event) {
    Some(SelectEvent::Selected(color)) => { /* Ok was pressed */ }
    Some(SelectEvent::Hovered(color)) => { /* highlight moved */ }
    None => {}
}
```

### Colours

Widgets take their colours from `ColorPalette`, never from constants:
`background`, `foreground`, `primary`, `secondary`, `muted`, `accent` and
`border`. Change the theme in `COLOR_PALETTE` in the firmware's `main.rs`.

## Creating widgets

1. Create `lib/lager/src/widgets/<name>.rs` with a struct that holds position, size and state.
2. Implement `Widget<FB, ColorPalette<C>>` to draw it, using palette colours.
3. Export it in [`widgets/mod.rs`](lib/lager/src/widgets/mod.rs).

Example: [`title.rs`](lib/lager/src/widgets/title.rs).

## Creating interactive widgets

Create a widget as above and also implement
[`InteractiveWidget`](lib/lager/src/widgets/interactive.rs):

```rust
pub trait InteractiveWidget {
    type Event;

    fn input(&mut self, event: InputEvent<Key>) -> Option<Self::Event>;
}
```

Update the widget's state in `input`, and return `Some(event)` only when the
window needs to react. The window must forward key events to the widget.

Example: [`select.rs`](lib/lager/src/widgets/select.rs), used in [`led.rs`](lib/lager/src/windows/led.rs).

## Adding a window

1. Create `lib/lager/src/windows/<name>.rs` with a struct that implements
   `Window` (see [How it works](#how-it-works)). Return
   `Some(WindowId::Home)` from `input` to go back.
   Example: [`led.rs`](lib/lager/src/windows/led.rs).
2. Add `mod <name>;` and `pub use <name>::*;` to
   [`windows/mod.rs`](lib/lager/src/windows/mod.rs).
3. Add a variant to [`WindowId`](lib/lager/src/windows/window_id.rs). It appears in the home menu
   automatically.
4. Add a field to `Windows` and a match arm in `get_mut`
   ([`windows.rs`](lib/lager/src/windows/windows.rs)).
5. Add an `init_<name>_window` function to [`init.rs`](firmware/lager-esp32s3/src/init.rs), then create
   the window in [`main.rs`](firmware/lager-esp32s3/src/main.rs) and pass it to `Windows`.

## Roadmap

- [x] App framework (windows, widgets)
- [x] Display driver
- [x] Keyboard driver
- [ ] SD storage driver
- [ ] Bluetooth
- [ ] Wi-Fi
- [ ] IR
- [ ] RFID
- [ ] Power supply

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for
details.
