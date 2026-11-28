use lager_core::{Module, ModuleId};

pub struct Modules<'a, K, W> {
    pub base: &'a mut dyn Module<K, W>,
}

impl<K, W> Modules<'_, K, W> {
    pub fn get_mut(&mut self, id: ModuleId) -> &mut dyn Module<K, W> {
        match id {
            ModuleId::Base => self.base,
        }
    }
}
