use lager_core::{Module, Modules};

use crate::ModuleId;

pub struct CommonModules<'a, K, W> {
    pub base: &'a mut dyn Module<K, W>,
}

impl<K, W> Modules for CommonModules<'_, K, W> {
    type Id = ModuleId;
    type Key = K;
    type Widget = W;

    fn get_mut(
        &mut self,
        id: Self::Id,
    ) -> &mut dyn Module<Self::Key, Self::Widget> {
        match id {
            ModuleId::Base => self.base,
        }
    }
}
