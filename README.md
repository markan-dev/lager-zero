# Lager Zero

## Overview

> [!WARNING]
> This project is currently under development.

**Lager Zero** is a bare-metal [Flipper Zero-like](https://flipper.net/)
multi-tool device built in Rust on the **ESP32-C6**. The codebase strictly
separates hardware-agnostic application logic and component drivers from
target-specific embedded firmware allowing core modules and peripheral drivers
to remain reusable and testable independently of the underlying microcontroller.

## Project Structure

The repository is split by target:

- **`lib/`**: platform-independent `no_std` libraries.
- **`firmware/`**: board-specific firmware and peripheral setup.

```text
lager-zero/
├── lib/
│   ├── lager/            -> no_std module definitions and app logic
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
