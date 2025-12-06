use std::hash::Hash;

use crate::JustString;

impl Hash for JustString<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        match self {
            Self::RefStr(s) => s.hash(state),
            Self::CowStr(s) => s.hash(state),
            Self::RefString(s) => s.hash(state),
            Self::String(s) => s.hash(state),
        }
    }
}
