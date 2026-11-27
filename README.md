# Lager Zero

Flipper 0 clone.

## Base module

- power supply
- storage (micro SD)
- display (SPI colored)
- keyboard

## Extension modules

- IR
- RFID
- NFC
- ANTENNA

pub enum Widget {
    Title(&'static str),
    Text { pos: Point, text: &'static str },
    List { pos: Point, items: [&'static str; MAX_LIST_ITEMS], selected: usize },
    Bar { pos: Point, size: Size, fraction: u8 }, // fraction 0..=255
    Chart { area: Rect, samples: Vec<i16, 64> }, // copies last N samples
    Separator { y: i32 },
}
