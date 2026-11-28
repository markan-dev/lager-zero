use core::time::Duration;

pub trait Timer {
    fn elapsed_time(&mut self) -> Duration;
}
