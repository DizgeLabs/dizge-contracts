//! Types that hold themselves, so that their JSON would never end.

use std::collections::HashSet;

use super::Check;
use crate::definition::Definition;

impl Check<'_> {
    pub fn endless(&mut self) {
        let types = &self.contract.types;
        let mut ending = HashSet::new();
        loop {
            let before = ending.len();
            for (name, definition) in types {
                if self.ends(definition, &ending) {
                    ending.insert(name.as_str());
                }
            }
            if ending.len() == before {
                break;
            }
        }
        for (name, definition) in types {
            if definition.fields.is_some() && !ending.contains(name.as_str()) {
                let hint = "let a field of the circle be absent or null";
                self.report(name, &format!("its JSON would never end; {hint}"));
            }
        }
    }

    /// Whether some JSON of the type is complete, when that is known of the types in `ending`.
    fn ends(&self, definition: &Definition, ending: &HashSet<&str>) -> bool {
        // A type of another contract is looked at there.
        let known = |name: &String| {
            ending.contains(name.as_str()) || !self.contract.types.contains_key(name)
        };
        if let Some(type_ref) = &definition.type_ref {
            let may_be_empty = type_ref.list && definition.min_items.is_none_or(|min| min == 0);
            return type_ref.nullable || may_be_empty || known(&type_ref.name);
        }
        if let Some(names) = &definition.one_of {
            return names.iter().any(known);
        }
        let mut fields = definition.fields.iter().flatten();
        fields.all(|(field, definition)| field.optional || self.ends(definition, ending))
    }
}
