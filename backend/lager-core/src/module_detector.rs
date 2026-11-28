use crate::ModuleId;

pub trait ModuleDetector {
    #[must_use]
    fn detect(&mut self) -> ModuleId;
}
