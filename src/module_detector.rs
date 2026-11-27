use crate::api::{ModuleDetector, ModuleId};

pub struct ModuleDetectorMock;

impl ModuleDetector for ModuleDetectorMock {
    fn detect(&mut self) -> ModuleId {
        ModuleId::Base
    }
}
