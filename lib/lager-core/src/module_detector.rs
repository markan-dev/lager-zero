pub trait ModuleDetector {
    type Id;

    #[must_use]
    fn detect(&mut self) -> Self::Id;
}
