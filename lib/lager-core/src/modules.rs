use crate::Window;

pub trait AppWindows<FB, C> {
    type Id;
    type Key;

    #[must_use]
    fn get_mut(
        &mut self,
        id: Self::Id,
    ) -> &mut dyn Window<FB, C, Key = Self::Key, Id = Self::Id>;
}
