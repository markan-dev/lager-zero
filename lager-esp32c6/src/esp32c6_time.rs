use esp_hal::time::Instant;
use lager::core::Time;

pub struct Esp32c6Time;

impl Time for Esp32c6Time {
    fn now_micros(&self) -> u64 {
        Instant::now().duration_since_epoch().as_micros()
    }
}
