use std::{fmt::Display, ops::Deref};

use crate::JustString;

impl Default for JustString<'_> {
    fn default() -> Self {
        Self::RefStr("")
    }
}

impl Deref for JustString<'_> {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        match self {
            Self::RefStr(s) => s,
            Self::CowStr(s) => s,
            Self::RefString(s) => s,
            Self::String(s) => s,
        }
    }
}

impl Display for JustString<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RefStr(s) => s.fmt(f),
            Self::CowStr(s) => s.fmt(f),
            Self::RefString(s) => s.fmt(f),
            Self::String(s) => s.fmt(f),
        }
    }
}
