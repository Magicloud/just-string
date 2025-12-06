use std::{
    borrow::Cow, convert::Infallible, error::Error, ffi::OsString, ops::Deref, path::PathBuf,
    rc::Rc, str::FromStr, sync::Arc,
};

use crate::JustString;

impl<'a> From<&'a JustString<'_>> for Cow<'a, str> {
    fn from(value: &'a JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => Cow::Borrowed(s),
            JustString::CowStr(s) => s.clone(),
            JustString::RefString(s) => Cow::Borrowed(s),
            JustString::String(s) => Cow::Borrowed(s),
        }
    }
}

// So sad I cannot do this.
// impl<A: From<String>> From<JustString<'_>> for A

impl From<JustString<'_>> for Arc<str> {
    fn from(value: JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => s.into(),
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl From<JustString<'_>> for Box<dyn Error + '_> {
    fn from(value: JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => s.into(),
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl From<JustString<'_>> for Box<dyn Error + Send + Sync + '_> {
    fn from(value: JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => s.into(),
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl From<JustString<'_>> for Box<str> {
    fn from(value: JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => s.into(),
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl<'a> From<JustString<'a>> for Cow<'a, str> {
    fn from(value: JustString<'a>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => s,
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl From<JustString<'_>> for OsString {
    fn from(value: JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => String::from(s).into(),
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl From<JustString<'_>> for PathBuf {
    fn from(value: JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => String::from(s).into(),
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl From<JustString<'_>> for Rc<str> {
    fn from(value: JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => s.into(),
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl From<JustString<'_>> for Vec<u8> {
    fn from(value: JustString<'_>) -> Self {
        match value {
            JustString::RefStr(s) => s.into(),
            JustString::CowStr(s) => String::from(s).into(),
            JustString::RefString(s) => s.deref().into(),
            JustString::String(s) => s.into(),
        }
    }
}

impl FromStr for JustString<'_> {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(JustString::String(s.to_owned()))
    }
}
