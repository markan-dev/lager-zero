use crate::Module;

pub trait Modules<FB, C> {
    type Id;
    type Key;

    #[must_use]
    fn get_mut(
        &mut self,
        id: Self::Id,
    ) -> &mut dyn Module<FB, C, Key = Self::Key>;
}
