use lager_core::{ModuleDetector, ModuleId};

pub struct ResistanceModuleDetector;

impl ModuleDetector for ResistanceModuleDetector {
    fn detect(&mut self) -> ModuleId {
        ModuleId::Base
    }
}
