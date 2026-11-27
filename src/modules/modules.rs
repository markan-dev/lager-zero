use crate::api::{Module, ModuleId};

pub struct Modules<'a> {
    pub base: &'a mut dyn Module,
}

impl Modules<'_> {
    pub fn get_mut(&mut self, id: ModuleId) -> &mut dyn Module {
        match id {
            ModuleId::Base => self.base,
        }
    }
}
