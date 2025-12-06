use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

use crate::JustString;

impl PartialEq for JustString<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::RefStr(a), Self::RefStr(b)) => a == b,
            (Self::RefStr(a), Self::RefString(b)) => a == b,
            (Self::RefStr(a), Self::String(b)) => a == b,
            (Self::RefString(a), Self::RefStr(b)) => a == b,
            (Self::RefString(a), Self::RefString(b)) => a == b,
            (Self::RefString(a), Self::String(b)) => *a == b,
            (Self::String(a), Self::RefStr(b)) => a == b,
            (Self::String(a), Self::RefString(b)) => a == *b,
            (Self::String(a), Self::String(b)) => a == b,
            (Self::RefStr(a), Self::CowStr(b)) => a == b,
            (Self::CowStr(a), Self::RefStr(b)) => a == b,
            (Self::CowStr(a), Self::CowStr(b)) => a == b,
            (Self::CowStr(a), Self::RefString(b)) => a == *b,
            (Self::CowStr(a), Self::String(b)) => a == b,
            (Self::RefString(a), Self::CowStr(b)) => *a == b,
            (Self::String(a), Self::CowStr(b)) => a == b,
        }
    }
}

impl PartialEq<&str> for JustString<'_> {
    fn eq(&self, other: &&str) -> bool {
        match self {
            Self::RefStr(s) => s == other,
            Self::CowStr(s) => s == other,
            Self::RefString(s) => s == other,
            Self::String(s) => s == other,
        }
    }
}

impl PartialEq<JustString<'_>> for &str {
    fn eq(&self, other: &JustString<'_>) -> bool {
        match other {
            JustString::RefStr(s) => self == s,
            JustString::CowStr(s) => self == s,
            JustString::RefString(s) => self == s,
            JustString::String(s) => self == s,
        }
    }
}

impl<'a> PartialEq<Cow<'a, str>> for JustString<'_> {
    fn eq(&self, other: &Cow<'a, str>) -> bool {
        match self {
            Self::RefStr(s) => s == other,
            Self::CowStr(s) => s == other,
            Self::RefString(s) => *s == other,
            Self::String(s) => s == other,
        }
    }
}

impl PartialEq<JustString<'_>> for Cow<'_, str> {
    fn eq(&self, other: &JustString<'_>) -> bool {
        match other {
            JustString::RefStr(s) => self == s,
            JustString::CowStr(s) => self == s,
            JustString::RefString(s) => self == *s,
            JustString::String(s) => self == s,
        }
    }
}

impl PartialEq<Path> for JustString<'_> {
    fn eq(&self, other: &Path) -> bool {
        match self {
            Self::RefStr(s) => *s == other,
            Self::CowStr(s) => **s == *other,
            Self::RefString(s) => *s == other,
            Self::String(s) => s == other,
        }
    }
}

impl PartialEq<JustString<'_>> for Path {
    fn eq(&self, other: &JustString<'_>) -> bool {
        match other {
            JustString::RefStr(s) => self == *s,
            JustString::CowStr(s) => *self == **s,
            JustString::RefString(s) => self == *s,
            JustString::String(s) => self == s,
        }
    }
}

impl PartialEq<PathBuf> for JustString<'_> {
    fn eq(&self, other: &PathBuf) -> bool {
        match self {
            Self::RefStr(s) => *s == other,
            Self::CowStr(s) => **s == *other,
            Self::RefString(s) => *s == other,
            Self::String(s) => s == other,
        }
    }
}

impl PartialEq<JustString<'_>> for PathBuf {
    fn eq(&self, other: &JustString<'_>) -> bool {
        match other {
            JustString::RefStr(s) => self == *s,
            JustString::CowStr(s) => *self == **s,
            JustString::RefString(s) => self == *s,
            JustString::String(s) => self == s,
        }
    }
}

impl PartialEq<str> for JustString<'_> {
    fn eq(&self, other: &str) -> bool {
        match self {
            Self::RefStr(s) => *s == other,
            Self::CowStr(s) => s == other,
            Self::RefString(s) => *s == other,
            Self::String(s) => s == other,
        }
    }
}

impl PartialEq<JustString<'_>> for str {
    fn eq(&self, other: &JustString<'_>) -> bool {
        match other {
            JustString::RefStr(s) => s == other,
            JustString::CowStr(s) => s == other,
            JustString::RefString(s) => ***s == **other,
            JustString::String(s) => **s == **other,
        }
    }
}

impl PartialOrd for JustString<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
