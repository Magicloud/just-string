use std::fmt::Display;

use crate::JustString;

impl Default for JustString<'_> {
    fn default() -> Self {
        Self::RefStr("")
    }
}

impl Display for JustString<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}
