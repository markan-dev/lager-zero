use lager_core::ModuleDetector;

use crate::ModuleId;

pub struct ResistanceModuleDetector;

impl ModuleDetector for ResistanceModuleDetector {
    type Id = ModuleId;

    fn detect(&mut self) -> ModuleId {
        ModuleId::Base
    }
}
