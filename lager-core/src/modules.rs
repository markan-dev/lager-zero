use crate::Module;

pub trait Modules {
    type Id;
    type Key;
    type Widget;

    #[must_use]
    fn get_mut(
        &mut self,
        id: Self::Id,
    ) -> &mut dyn Module<Self::Key, Self::Widget>;
}
