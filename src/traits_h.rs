use std::{hash::Hash, ops::Deref};

use crate::JustString;

impl Hash for JustString<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.deref().hash(state);
    }
}
