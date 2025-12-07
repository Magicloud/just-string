use std::{ffi::OsStr, ops::Deref, path::Path};

use crate::JustString;

impl JustString<'_> {}

impl AsRef<[u8]> for JustString<'_> {
    fn as_ref(&self) -> &[u8] {
        match self {
            Self::RefStr(s) => s.as_ref(),
            Self::CowStr(s) => s.as_ref().as_ref(),
            Self::RefString(s) => s.as_ref(),
            Self::String(s) => s.as_ref(),
            Self::BoxStr(s) => s.as_ref().as_bytes(),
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
            Self::BoxStr(s) => s.as_ref().as_ref(),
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
            Self::BoxStr(s) => s.as_ref().as_ref(),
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
            Self::BoxStr(s) => s.as_ref(),
        }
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
            Self::BoxStr(s) => s,
        }
    }
}
