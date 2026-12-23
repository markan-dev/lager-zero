use lager_core::{AppWindows, Window};

use crate::windows::WindowId;

pub struct Windows<'a, FB, C, K, I> {
    pub base: &'a mut dyn Window<FB, C, Key = K, Id = I>,
    pub led: &'a mut dyn Window<FB, C, Key = K, Id = I>,
}

impl<FB, C, K> AppWindows<FB, C> for Windows<'_, FB, C, K, WindowId> {
    type Id = WindowId;
    type Key = K;

    fn get_mut(
        &mut self,
        id: Self::Id,
    ) -> &mut dyn Window<FB, C, Key = K, Id = Self::Id> {
        match id {
            WindowId::Home => self.base,
            WindowId::Led => self.led,
        }
    }
}
