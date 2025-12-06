use std::ops::Deref;

use crate::JustString;

impl Ord for JustString<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.deref().cmp(&**other)
    }
}
