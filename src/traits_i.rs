use std::{ops::Index, slice::SliceIndex};

use crate::JustString;

impl<I> Index<I> for JustString<'_>
where
    I: SliceIndex<str>,
{
    type Output = <I as SliceIndex<str>>::Output;

    fn index(&self, index: I) -> &Self::Output {
        match self {
            Self::RefStr(s) => &s[index],
            Self::CowStr(s) => &s[index],
            Self::RefString(s) => &s[index],
            Self::String(s) => &s[index],
        }
    }
}
