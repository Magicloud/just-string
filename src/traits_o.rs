use std::borrow::Cow;

use crate::JustString;

impl Ord for JustString<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Self::RefStr(a), Self::RefStr(b)) => a.cmp(b),
            (Self::RefStr(a), Self::RefString(b)) => (*a).cmp(*b),
            (Self::RefStr(a), Self::String(b)) => (*a).cmp(b),
            (Self::RefString(a), Self::RefStr(b)) => (***a).cmp(*b),
            (Self::RefString(a), Self::RefString(b)) => a.cmp(b),
            (Self::RefString(a), Self::String(b)) => (*a).cmp(b),
            (Self::String(a), Self::RefStr(b)) => (**a).cmp(*b),
            (Self::String(a), Self::RefString(b)) => a.cmp(b),
            (Self::String(a), Self::String(b)) => a.cmp(b),
            (Self::RefStr(a), Self::CowStr(b)) => (*a).cmp(b),
            (Self::CowStr(a), Self::RefStr(b)) => a.cmp(&(*b).into()),
            (Self::CowStr(a), Self::CowStr(b)) => a.cmp(b),
            (Self::CowStr(a), Self::RefString(b)) => a.cmp(&Cow::Borrowed(*b)),
            (Self::CowStr(a), Self::String(b)) => a.cmp(&Cow::Borrowed(b)),
            (Self::RefString(a), Self::CowStr(b)) => (a.as_str()).cmp(b),
            (Self::String(a), Self::CowStr(b)) => (a.as_str()).cmp(b),
        }
    }
}
