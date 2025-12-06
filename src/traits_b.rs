use std::borrow::Borrow;

use crate::JustString;

impl Borrow<str> for JustString<'_> {
    fn borrow(&self) -> &str {
        match self {
            Self::RefStr(s) => s,
            Self::CowStr(s) => s.as_ref(),
            Self::RefString(s) => s,
            Self::String(s) => s,
        }
    }
}
