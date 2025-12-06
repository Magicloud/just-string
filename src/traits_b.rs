use std::borrow::Borrow;

use crate::JustString;

impl Borrow<str> for JustString<'_> {
    fn borrow(&self) -> &str {
        self
    }
}
