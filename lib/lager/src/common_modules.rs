use lager_core::{Module, Modules};

use crate::ModuleId;

pub struct CommonModules<'a, FB, C, K> {
    pub base: &'a mut dyn Module<FB, C, Key = K>,
    pub led: &'a mut dyn Module<FB, C, Key = K>,
}

impl<FB, C, K> Modules<FB, C> for CommonModules<'_, FB, C, K> {
    type Id = ModuleId;
    type Key = K;

    fn get_mut(&mut self, id: Self::Id) -> &mut dyn Module<FB, C, Key = K> {
        match id {
            ModuleId::Base => self.base,
            ModuleId::Led => self.led,
        }
    }
}
