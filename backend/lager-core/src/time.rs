pub trait Time {
    fn now_micros(&self) -> u64;
}
