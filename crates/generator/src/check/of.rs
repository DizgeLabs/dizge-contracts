//! The rules of `of`. The code that uses a package says what the `T` of such a type is.

use super::Check;
use crate::base::find;
use crate::definition::{Definition, Fields};

impl Check<'_> {
    pub fn of(&mut self, place: &str, definition: &Definition, fields: &Fields) {
        let Some(of) = &definition.of else {
            return;
        };
        if !matches!(of.as_bytes(), [b'A'..=b'Z']) {
            self.report(place, "write one capital letter in `of`, such as `T`");
        }
        if find(self.contracts, self.contract, of).is_some() {
            self.report(place, &format!("there is a type `{of}` too"));
        }
        if definition.tag.is_some() {
            self.report(place, "write `of` or `tag`, not both");
        }
        let mut types = fields.values().filter_map(|field| field.type_ref.as_ref());
        if !types.any(|type_ref| type_ref.name == *of) {
            self.report(place, &format!("no field holds a `{of}`"));
        }
    }

    /// A type with `of` is not complete, so no other type can hold it.
    pub fn complete(&mut self, place: &str, name: &str) {
        let found = find(self.contracts, self.contract, name);
        if found.is_some_and(|(_, definition)| definition.of.is_some()) {
            let problem = format!("`{name}` has an `of`, so only code can use it");
            self.report(place, &problem);
        }
    }
}
