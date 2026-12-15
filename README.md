# Lager Zero

## Overview

> [!WARNING]
> This project is currently under development.

**Lager Zero** is a bare-metal [Flipper Zero-like](https://flipper.net/)
multi-tool device built in Rust on the **ESP32-C6**. The codebase strictly
separates hardware-agnostic application logic and component drivers from
target-specific embedded firmware allowing core modules and peripheral drivers
to remain reusable and testable independently of the underlying microcontroller.

## Table of Contents

- [Project Structure](#project-structure)
- [Hardware](#hardware)
- [Toolchain Setup](#toolchain-setup)
- [Flashing](#flashing)
- [Testing](#testing)
- [How It Works](#how-it-works)
- [Modules](#modules)
- [UI and Widgets](#ui-and-widgets)
- [Roadmap](#roadmap)
- [License](#license)

## Project Structure

The repository is split by target:

- **`lib/`**: platform-independent `no_std` libraries.
- **`firmware/`**: board-specific firmware and peripheral setup.

```text
lager-zero/
├── lib/
│   ├── lager/            -> no_std module definitions and app logic
│   │   └── src/
│   │       ├── modules/  -> modules (base, led, ...)
│   │       └── widgets/  -> reusable UI widgets (title, list, ...) and the
│   │                        `InteractiveWidget` trait
│   ├── lager-core/       -> base traits and structs
│   └── lager-drivers/    -> hal-independent drivers for components
└── firmware/
    └── lager-esp32c6/    -> ESP32-C6 firmware
```

### Architecture

The ESP binary is built on the main library and hardware drivers, both of which
build on the core library:

```mermaid
flowchart LR
  esp[lager-esp32c6] --> lager
  esp --> drivers
  drivers[lager-drivers] --> core[lager-core]
  lager --> core
```

| Crate            | Responsibility                                                                                           |
|------------------|----------------------------------------------------------------------------------------------------------|
| `lager-core`     | Traits only (`Module`, `Widget`, `Ui`, `Display`, `Keyboard`, `Storage`, `Timer`, `ModuleDetector`) and the `App` main loop. |
| `lager-drivers`  | HAL-independent implementations of the core traits built on `embedded-hal` (SPI display, matrix keyboard, button module detector, storage stub). |
| `lager`          | The actual application: modules, widgets, `Key`, `ColorPalette`, `ModuleId`, `CommonModules`, `EmbeddedUi`, `DeltaTimer`. |
| `lager-esp32c6`  | Board glue: pin assignment, peripheral initialisation, building the `App` and running it.                |

## Hardware

- **Board:** ESP32-C6
- **Display:** 128x160 LCD TFT display (ST7735S)
- **Input:** 3×3 button matrix (GPIO pins)

### Wiring

#### Display

| ST7735S | ESP32-C6 |
|---------|----------|
| SCK     | GPIO 6   |
| MOSI    | GPIO 7   |
| CS      | GPIO 10  |
| DC      | GPIO 2   |
| RST     | GPIO 3   |

#### Button Matrix

| Row | ESP32-C6 |
|-----|----------|
| 1   | GPIO 11  |
| 2   | GPIO 12  |
| 3   | GPIO 13  |

| Column | ESP32-C6 |
|--------|----------|
| 1      | GPIO 21  |
| 2      | GPIO 22  |
| 3      | GPIO 23  |

Key layout (`(column, row)` → key), as defined by the `keymap` function in
`firmware/lager-esp32c6/src/main.rs`:

| Position | Key     |
|----------|---------|
| (1, 0)   | `Up`    |
| (1, 2)   | `Down`  |
| (0, 1)   | `Left`  |
| (2, 1)   | `Right` |
| (1, 1)   | `Ok`    |
| (2, 0)   | `Back`  |

#### Module Switch Button

| Signal | ESP32-C6 |
|--------|----------|
| Output (held high) | GPIO 4 |
| Input (pull-down)  | GPIO 5 |

Each rising edge on the input cycles to the next module.

#### LED Module

| LED    | ESP32-C6 |
|--------|----------|
| Green  | GPIO 18  |
| Yellow | GPIO 19  |
| Red    | GPIO 20  |

## Toolchain Setup

### Option 1: Nix (Recommended)

Enter the development shell to load all dependencies.

For firmware binary:

```bash
cd firmware/lager-esp32c6
nix develop
```

For host library development:

```bash
cd lib
nix develop
```

### Option 2: Manual Installation

1. Install [Rust](https://rust-lang.org/tools/install/) via rustup (running
any cargo command in the repository will automatically install the toolchain
specified in rust-toolchain.toml):

2. Install [espflash](https://github.com/esp-rs/espflash) for flashing and serial monitoring:

```bash
cargo install espflash
```

## Flashing

1. Connect the ESP32-C6 to your machine via USB.
2. Flash the firmware:

```bash
cd firmware/lager-esp32c6
cargo run --release
```

## Testing

Run unit tests for the platform-independent libraries on your host machine:

```bash
cd lib
cargo test
```

The libraries are `#![no_std]` except under `cfg(test)`, so they can be tested
on the host without any hardware.

## How It Works

### The main loop

`lager_core::App` owns every piece of hardware abstraction and drives the
whole device. It is generic over the traits below, so nothing in it depends on
the ESP32:

| Trait            | Purpose                                         | Implemented by                    |
|------------------|-------------------------------------------------|-----------------------------------|
| `Storage`        | Key/value persistence (`read`/`write`/`delete`) | `SpiStorage` (currently a stub)   |
| `Ui`             | Renders a list of widgets                       | `EmbeddedUi`                      |
| `Display`        | Frame buffer access and `flush`                 | `SpiDisplay`                      |
| `Keyboard`       | Polls one `InputEvent` at a time                | `MatrixKeyboard`                  |
| `Timer`          | Time elapsed since the last call                | `DeltaTimer`                      |
| `ModuleDetector` | Tells which module is currently selected        | `ButtonModuleDetector`            |
| `Modules`        | Maps a module id to a `&mut dyn Module`         | `CommonModules`                   |

Every call to `App::step()` (called forever by `App::run()`) does the
following:

```mermaid
flowchart TD
  A[timer.elapsed_time] --> B[module_detector.detect]
  B --> C{module changed?}
  C -- yes --> D[old.unmount, new.mount]
  C -- no --> E
  D --> E[keyboard.poll_event]
  E --> F[module.input event]
  F --> G[module.process delta]
  G --> H[module.render -> widgets]
  H --> I[ui.render widgets]
```

1. Measure the time since the previous step (`delta`).
2. Ask the module detector which module is selected. If it changed, the
   previous module gets `unmount(storage)` and the new one `mount(storage)`.
3. Poll the keyboard. At most **one** event is read per step and it is only
   delivered to the active module.
4. Call `process(delta)` on the active module for time-based logic.
5. Call `render()` on the module, which returns its widgets, and hand them to
   the `Ui`.

Only the active module is ever updated or drawn; inactive modules are
idle until they are mounted again, so they should reset or persist any
state they care about in `unmount`/`mount`.

### Input

The keyboard produces `InputEvent<K>`:

```rust
pub enum InputEvent<K> {
    Pressed(K),
    Released(K),
}
```

`K` is the key type chosen by the application. `lager` uses the `Key` enum
(`Up`, `Down`, `Left`, `Right`, `Ok`, `Back`). The mapping from matrix
position to `Key` is a plain function (`KeyMap<K> = fn((usize, usize)) ->
Option<K>`) supplied by the firmware, so different boards can wire the matrix
differently without touching the application.
`InputEvent::map_key` can be used to translate or filter keys.

### Module switching

`ButtonModuleDetector` cycles through the variants of the `ModuleId` enum
(via `strum::EnumIter`) on every rising edge of its input pin. The order of the
variants in `ModuleId` is therefore the order in which modules are visited, and
the `#[default]` variant (`Base`) is both the starting module and the fallback.

## Modules

A **module** is a self-contained feature of the device (LED control, Wi-Fi
scanner, IR remote...). Modules implement the `lager_core::Module` trait:

```rust
pub trait Module<FB, C> {
    type Key;

    fn mount(&mut self, storage: &mut dyn Storage);
    fn input(&mut self, event: InputEvent<Self::Key>);
    fn process(&mut self, delta: Duration);
    fn render(&self) -> Vec<&dyn Widget<FB, C>, MAX_WIDGET_COUNT>;
    fn unmount(&mut self, storage: &mut dyn Storage);
}
```

| Method    | When it is called                          | Typical use                                           |
|-----------|--------------------------------------------|-------------------------------------------------------|
| `mount`   | When the module becomes active             | Load settings from storage, restore hardware state    |
| `input`   | When a key event arrives while active      | Forward to widgets, react to key presses              |
| `process` | Every step while active                    | Timers, animations, polling peripherals               |
| `render`  | Every step while active                    | Return the widgets to draw (max `MAX_WIDGET_COUNT` = 16) |
| `unmount` | When another module becomes active         | Save settings, switch hardware off                    |

`FB` is the frame buffer type and `C` the colour palette type. Modules in
`lager` are generic over them and are constrained to the
`embedded-graphics` `DrawTarget` world:

```rust
impl<FB, C> Module<FB, ColorPalette<C>> for MyModule
where
    FB: DrawTarget<Color = C, Error = !>,
    C: PixelColor,
```

### Existing modules

| Module       | File                          | Description                                                                 |
|--------------|-------------------------------|-----------------------------------------------------------------------------|
| `BaseModule` | `lib/lager/src/modules/base.rs` | Default/home module showing a title and a static list.                      |
| `LedModule`  | `lib/lager/src/modules/led.rs`  | Toggles three LEDs from a list. Generic over `embedded_hal::digital::OutputPin`, so it holds pins directly. Turns all LEDs off in `unmount` and re-applies the on-screen state in `mount`. |

### Implementing a new module

The example below adds a `BlinkModule` that blinks a single pin.

#### 1. Create the module

`lib/lager/src/modules/blink.rs`:

```rust
use core::time::Duration;

use embedded_graphics::prelude::*;
use embedded_hal::digital::OutputPin;
use heapless::Vec;
use lager_core::{InputEvent, MAX_WIDGET_COUNT, Module, Storage, Widget};

use crate::widgets::TitleWidget;
use crate::{ColorPalette, Key};

pub struct BlinkModule<O> {
    title: TitleWidget,
    pin: O,
    elapsed: Duration,
    enabled: bool,
    high: bool,
}

impl<O> BlinkModule<O> {
    #[must_use]
    pub const fn new(pin: O) -> Self {
        Self {
            title: TitleWidget::new("Blink Module", 20),
            pin,
            elapsed: Duration::ZERO,
            enabled: false,
            high: false,
        }
    }
}

impl<FB, C, O> Module<FB, ColorPalette<C>> for BlinkModule<O>
where
    FB: DrawTarget<Color = C, Error = !>,
    C: PixelColor,
    O: OutputPin,
{
    type Key = Key;

    fn mount(&mut self, _storage: &mut dyn Storage) {}

    fn input(&mut self, event: InputEvent<Key>) {
        if let InputEvent::Pressed(Key::Ok) = event {
            self.enabled = !self.enabled;
        }
    }

    fn process(&mut self, delta: Duration) {
        if !self.enabled {
            return;
        }
        self.elapsed += delta;
        if self.elapsed >= Duration::from_millis(500) {
            self.elapsed = Duration::ZERO;
            self.high = !self.high;
            let _ = self.pin.set_state(self.high.into());
        }
    }

    fn render(
        &self,
    ) -> Vec<&dyn Widget<FB, ColorPalette<C>>, MAX_WIDGET_COUNT> {
        Vec::from_array([&self.title])
    }

    fn unmount(&mut self, _storage: &mut dyn Storage) {
        let _ = self.pin.set_low();
    }
}
```

Guidelines:

- Keep hardware access behind `embedded-hal` traits (`OutputPin`, `InputPin`,
  `SpiDevice`, ...) so the module stays testable on the host.
- Put UI state in widgets (see below) and keep the module as glue between
  input, hardware and widgets: forward key events to interactive widgets and
  react to the events they return.
- Always leave hardware in a safe state in `unmount`.
- `render` takes `&self`, so do all mutation in `input`/`process`.
- Do not allocate: the crates are `no_std` and use `heapless` collections.

#### 2. Export it

`lib/lager/src/modules/mod.rs`:

```rust
mod base;
mod blink;
mod led;

pub use base::*;
pub use blink::*;
pub use led::*;
```

#### 3. Register an id

`lib/lager/src/module_id.rs` – add a variant. The position decides the order
in which the switch button cycles through modules:

```rust
pub enum ModuleId {
    #[default]
    Base,
    Led,
    Blink,
}
```

#### 4. Add it to `CommonModules`

`lib/lager/src/common_modules.rs` – add a field and a match arm (the match is
exhaustive, so the compiler will remind you):

```rust
pub struct CommonModules<'a, FB, C, K> {
    pub base: &'a mut dyn Module<FB, C, Key = K>,
    pub led: &'a mut dyn Module<FB, C, Key = K>,
    pub blink: &'a mut dyn Module<FB, C, Key = K>,
}

// in get_mut:
ModuleId::Blink => self.blink,
```

#### 5. Construct it in the firmware

`firmware/lager-esp32c6/src/init.rs`:

```rust
pub fn init_blink_module(pin: AnyPin<'_>) -> BlinkModule<Output<'_>> {
    BlinkModule::new(Output::new(pin, Level::Low, OutputConfig::default()))
}
```

`firmware/lager-esp32c6/src/main.rs`:

```rust
let mut blink_module = init_blink_module(peripherals.GPIO8.into());

let modules = CommonModules {
    base: &mut base_module,
    led: &mut led_module,
    blink: &mut blink_module,
};
```

Remember to document new pins in the [Wiring](#wiring) section.

#### Checklist

- [ ] `modules/<name>.rs` implementing `Module`
- [ ] `pub use` in `modules/mod.rs`
- [ ] New `ModuleId` variant
- [ ] New field + match arm in `CommonModules`
- [ ] `init_*` function and wiring in the firmware
- [ ] Unit tests with mock `embedded-hal` pins (optional but encouraged)

## UI and Widgets

### How the UI works

Rendering is split into three layers:

```mermaid
flowchart LR
  M[Module::render] -->|Vec of &dyn Widget| U[EmbeddedUi]
  U -->|buf + palette| W[Widget::render]
  W -->|draw| FB[Display frame buffer]
  U -->|flush| D[Display]
```

1. **Module** decides *what* to show: `render()` returns a `heapless::Vec` of
   up to 16 `&dyn Widget` references.
2. **`EmbeddedUi`** (implements `Ui`) owns the `Display` and the
   `ColorPalette`. For each frame it takes the frame buffer from the display,
   calls `Widget::render(buf, &palette)` on every widget **in order** (later
   widgets draw on top of earlier ones) and then calls `display.flush()`.
3. **`Display`** (`SpiDisplay`) exposes an in-memory frame buffer
   (`embedded-graphics-framebuf`). `flush` pushes the whole buffer to the
   ST7735S over SPI and clears the buffer with the background colour for the
   next frame.

Frames are redrawn from scratch on every step, so widgets must be stateless
with respect to the screen: everything needed to draw is kept in the widget
struct and the palette.

The screen is 160×128 px in landscape (the display is rotated 90°).

### Colour palette

Widgets never hardcode colours. They use the semantic `ColorPalette<C>`
supplied by the firmware (see `COLOR_PALETTE` in `main.rs`), so the whole theme
can be changed in one place:

| Field        | Intended use                          |
|--------------|---------------------------------------|
| `background` | Screen clear colour                   |
| `foreground` | Default text                          |
| `primary`    | Highlighted / selected elements       |
| `secondary`  | Surfaces such as banners, idle rows   |
| `muted`      | Subtle strokes and disabled elements  |
| `accent`     | Emphasis                              |
| `border`     | Outlines                              |

### The `Widget` trait

```rust
pub trait Widget<FB, C> {
    fn render(&self, buf: &mut FB, palette: &C);
}
```

A widget only needs to know how to draw itself on a frame buffer. `FB` and
`C` are generic so that `lager-core` stays independent of
`embedded-graphics`; widgets in `lager` fix `C` to `ColorPalette<C>` and `FB`
to any `DrawTarget`.

### Existing widgets

| Widget        | File                              | Description                                                                 |
|---------------|-----------------------------------|-----------------------------------------------------------------------------|
| `TitleWidget` | `lib/lager/src/widgets/title.rs`  | Full-width banner with centred text. `new(title, height)`, `set(title)`.    |
| `ListWidget<N, CAP>` | `lib/lager/src/widgets/list.rs` | Vertical list of up to `N` rows (each text up to `CAP` chars) with optional right-aligned labels. Interactive: handles `Up`/`Down` navigation (wrapping) and emits `ListEvent::Selected(index)` when `Ok` is pressed. |

### Interactive widgets

`Widget` is render-only on purpose: rendering takes `&self` and is driven by the
`Ui`, while input needs `&mut self` and is driven by the owning module (which
decides which widget receives which event). Widgets that react to keys
additionally implement the `InteractiveWidget` trait from `lager`:

```rust
pub trait InteractiveWidget {
    type Event;
    fn input(&mut self, event: InputEvent<Key>) -> Option<Self::Event>;
}
```

The widget updates its own state (e.g. the hovered row) and returns
`Some(event)` only when something happened that the module should act on. The
module keeps the concrete widget, forwards key events to it and matches on the
result. `ListWidget` returns `ListEvent::Selected(index)` when `Ok` is pressed,
which is how `LedModule` toggles an LED:

```rust
fn input(&mut self, event: InputEvent<Key>) {
    if let Some(ListEvent::Selected(index)) = self.ui.leds.input(event) {
        self.ui.leds.set_label(index, "ON"); // update what is displayed
        // ...and drive the hardware
    }
}
```

Purely visual state such as the hovered row stays inside the widget, so modules
that don't care about it (like `BaseModule`) can simply ignore the returned
event: `let _ = self.ui.options.input(event);`.

Useful `ListWidget` accessors: `active()` (an `Ok` press is currently held),
`hovered()`, `item(i)`, `label(i)`, `set_item(i, text)`, `set_label(i, text)`,
`items()`, `labels()`.

### Implementing a new widget

The example below adds a `ProgressBarWidget`.

#### 1. Create the widget

`lib/lager/src/widgets/progress_bar.rs`:

```rust
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{PrimitiveStyleBuilder, Rectangle};
use lager_core::Widget;

use crate::ColorPalette;

pub struct ProgressBarWidget {
    pos: Point,
    size: Size,
    /// 0..=100
    percent: u8,
}

impl ProgressBarWidget {
    #[must_use]
    pub const fn new(pos: Point, size: Size) -> Self {
        Self { pos, size, percent: 0 }
    }

    pub const fn set(&mut self, percent: u8) {
        self.percent = if percent > 100 { 100 } else { percent };
    }
}

impl<FB, C> Widget<FB, ColorPalette<C>> for ProgressBarWidget
where
    FB: DrawTarget<Color = C, Error = !>,
    C: PixelColor,
{
    fn render(&self, buf: &mut FB, palette: &ColorPalette<C>) {
        // Outline
        let outline = PrimitiveStyleBuilder::new()
            .fill_color(palette.secondary)
            .stroke_color(palette.border)
            .stroke_width(1)
            .build();
        Rectangle::new(self.pos, self.size)
            .into_styled(outline)
            .draw(buf);

        // Filled part
        let fill_width = self.size.width * u32::from(self.percent) / 100;
        Rectangle::new(self.pos, Size::new(fill_width, self.size.height))
            .into_styled(PrimitiveStyleBuilder::new().fill_color(palette.primary).build())
            .draw(buf);
    }
}
```

Guidelines:

- Use only colours from the `ColorPalette`.
- Keep layout data (position, size, gap) in the widget; modules decide where it
  goes.
- Drawing is infallible (`Error = !`), so the result of `draw` can be ignored.
- Use [`embedded-layout`](https://crates.io/crates/embedded-layout)
  (`align_to`, `translate`) for alignment, as `TitleWidget` and `ListWidget`
  do, instead of computing text offsets by hand.
- Store text in `heapless::String<CAP>` if it needs to change at runtime, or in
  `&'static str` if it does not.
- If the widget reacts to keys, implement `InteractiveWidget` (see
  [below](#making-a-widget-interactive)) instead of inventing an ad-hoc method.
- Mind the budget: a module can return at most `MAX_WIDGET_COUNT` (16) widgets.

#### 2. Export it

`lib/lager/src/widgets/mod.rs`:

```rust
mod list;
mod progress_bar;
mod title;

pub use list::*;
pub use progress_bar::*;
pub use title::*;
```

#### 3. Use it in a module

```rust
pub struct MyModule {
    title: TitleWidget,
    progress: ProgressBarWidget,
}

// in Module::process
self.progress.set(new_percent);

// in Module::render
Vec::from_array([&self.title, &self.progress])
```

#### Making a widget interactive

Implement `InteractiveWidget` and define an event type for what the owner needs
to know. Example: a `ToggleWidget` that reports when it is switched.

```rust
use lager_core::InputEvent;

use crate::widgets::InteractiveWidget;
use crate::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleEvent {
    Changed(bool),
}

pub struct ToggleWidget {
    on: bool,
}

impl InteractiveWidget for ToggleWidget {
    type Event = ToggleEvent;

    fn input(&mut self, event: InputEvent<Key>) -> Option<ToggleEvent> {
        if let InputEvent::Pressed(Key::Ok) = event {
            self.on = !self.on;
            return Some(ToggleEvent::Changed(self.on));
        }
        None
    }
}
// ...plus `impl Widget<FB, ColorPalette<C>> for ToggleWidget` to draw it.
```

Rules of thumb: keep UI-only state in the widget, return an event only for
things the module must act on, and never perform hardware access in the widget.

`Vec::from_array` needs an array whose length is at most
`MAX_WIDGET_COUNT`; for a variable number of widgets use `Vec::new()` and
`push`.

### Replacing the rendering backend

Because modules only see `Widget`, `Ui` and `Display` traits, the UI can be
retargeted without touching modules: implement `Display` for a new screen
(e.g. a different controller or a desktop simulator) and hand it to
`EmbeddedUi`, or implement `Ui` entirely to render in a different way.

## Roadmap

- [x] App framework (module switching, ui)
- [x] Display driver
- [x] Keyboard driver
- [ ] Bluetooth module
- [ ] Wi-Fi module
- [ ] IR module
- [ ] Power supply
- [ ] RFID module
- [ ] Network module
- [ ] SD storage driver

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for
details.
