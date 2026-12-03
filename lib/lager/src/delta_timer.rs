use core::time::Duration;

use lager_core::Timer;

pub trait Time {
    fn now_micros(&self) -> u64;
}

#[derive(Debug, Clone)]
pub struct DeltaTimer<T> {
    time: T,
    last_update_micros: u64,
}

impl<T: Time> DeltaTimer<T> {
    #[must_use]
    pub fn new(time: T) -> Self {
        let last_update_micros = time.now_micros();
        Self {
            time,
            last_update_micros,
        }
    }
}

impl<T> Timer for DeltaTimer<T>
where
    T: Time,
{
    fn elapsed_time(&mut self) -> Duration {
        let now = self.time.now_micros();
        let elapsed_micros = now.wrapping_sub(self.last_update_micros);
        self.last_update_micros = now;
        Duration::from_micros(elapsed_micros)
    }
}
