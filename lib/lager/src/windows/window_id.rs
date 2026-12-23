use enum_iterator::Sequence;
use strum::AsRefStr;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Sequence, AsRefStr)]
#[strum(serialize_all = "UPPERCASE")]
pub enum WindowId {
    #[default]
    Home,
    Led,
}
