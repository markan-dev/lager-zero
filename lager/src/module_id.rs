use strum::EnumIter;

#[derive(
    Default, Debug, Clone, Hash, Copy, PartialEq, Eq, PartialOrd, Ord, EnumIter,
)]
pub enum ModuleId {
    #[default]
    Base,
    Led,
}
