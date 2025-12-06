use std::{borrow::Cow, ffi::OsStr, ops::Add, path::Path};

use crate::JustString;

impl<'x> Add<&'x str> for JustString<'x> {
    type Output = Self;

    fn add(self, rhs: &'x str) -> Self::Output {
        match self {
            Self::RefStr(s) => Self::CowStr(Cow::Borrowed(s) + rhs),
            Self::RefString(s) => Self::String(s.clone() + rhs),
            Self::CowStr(s) => Self::CowStr(s + rhs),
            Self::String(s) => Self::String(s + rhs),
        }
    }
}

impl AsRef<[u8]> for JustString<'_> {
    fn as_ref(&self) -> &[u8] {
        match self {
            Self::RefStr(s) => s.as_ref(),
            Self::CowStr(s) => s.as_ref().as_ref(),
            Self::RefString(s) => s.as_ref(),
            Self::String(s) => s.as_ref(),
        }
    }
}

impl AsRef<OsStr> for JustString<'_> {
    fn as_ref(&self) -> &OsStr {
        match self {
            Self::RefStr(s) => s.as_ref(),
            Self::CowStr(s) => s.as_ref().as_ref(),
            Self::RefString(s) => s.as_ref(),
            Self::String(s) => s.as_ref(),
        }
    }
}

impl AsRef<Path> for JustString<'_> {
    fn as_ref(&self) -> &Path {
        match self {
            Self::RefStr(s) => s.as_ref(),
            Self::CowStr(s) => s.as_ref().as_ref(),
            Self::RefString(s) => s.as_ref(),
            Self::String(s) => s.as_ref(),
        }
    }
}

impl AsRef<str> for JustString<'_> {
    fn as_ref(&self) -> &str {
        match self {
            Self::RefStr(s) => s,
            Self::CowStr(s) => s.as_ref(),
            Self::RefString(s) => s.as_ref(),
            Self::String(s) => s.as_ref(),
        }
    }
}
