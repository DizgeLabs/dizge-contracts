//! Names that differ in the contract and are one name in the code, or none at all.

use std::collections::{HashMap, HashSet};

use super::Check;
use crate::contract::Language;
use crate::definition::{Choices, Fields};
use crate::rust::{constant_name, enum_name, field_name, variant_name};

/// Types that the code of a Rust package uses by these names.
const TAKEN: &str = "BTreeMap Box Checked Deserialize Deserializer Error LazyLock Object Option Registry \
    Result Self Serialize String Validator Value Vec Visitor";

/// The fields of a type or of an event.
struct Object<'a> {
    place: &'a str,
    name: &'a str,
    fields: &'a Fields,
    open: bool,
}

impl Check<'_> {
    pub fn names(&mut self) {
        let contract = self.contract;
        let types = contract.types.iter().filter_map(|(name, definition)| {
            Some(Object {
                place: name,
                name,
                fields: definition.fields.as_ref()?,
                open: definition.open,
            })
        });
        let events = contract.events.iter().filter_map(|(place, event)| {
            Some(Object {
                place,
                name: &event.data,
                fields: event.fields.as_ref()?,
                open: false,
            })
        });
        let objects: Vec<_> = types.chain(events).collect();

        if contract.languages.contains(&Language::Rust) {
            self.rust_names(&objects);
        }
        if contract.languages.contains(&Language::TypeScript) {
            self.javascript_names(&objects);
        }
        self.enums_of_fields(&objects);
    }

    /// `{ "__proto__": 1 }` in the code of JavaScript is an object without this field.
    fn javascript_names(&mut self, objects: &[Object]) {
        for object in objects {
            let tag = self.contract.types.get(object.name);
            let tag = tag.and_then(|definition| definition.tag.as_ref());
            let mut names = object.fields.keys().map(|field| &field.name);
            if names.any(|name| name == "__proto__")
                || tag.is_some_and(|tag| tag.field == "__proto__")
            {
                self.report(object.place, "JavaScript cannot have a field `__proto__`");
            }
        }
    }

    fn rust_names(&mut self, objects: &[Object]) {
        let contract = self.contract;
        let data = objects.iter().map(|object| object.name);
        let types: HashSet<_> = contract
            .types
            .keys()
            .map(String::as_str)
            .chain(data)
            .collect();
        for name in TAKEN.split_whitespace().filter(|name| types.contains(name)) {
            self.report(name, &format!("the Rust package has a `{name}` of its own"));
        }

        for (name, definition) in &contract.types {
            if let Some(Choices(values)) = &definition.choices {
                self.one_name_each(name, values.keys(), variant_name);
            }
        }
        for object in objects {
            let names = object.fields.keys().map(|field| &field.name);
            self.one_name_each(object.place, names.clone(), field_name);
            if object.open && names.clone().any(|name| field_name(name) == "rest") {
                self.report(
                    object.place,
                    "Rust keeps the unknown fields of an open type in `rest`, so no field has this name",
                );
            }
            for (field, definition) in object.fields {
                if let Some(Choices(values)) = &definition.choices {
                    let place = format!("{}.{}", object.place, field.name);
                    self.one_name_each(&place, values.keys(), variant_name);
                }
            }
        }
        self.one_name_each("operations", contract.operations.keys(), constant_name);
    }

    fn one_name_each<'a>(
        &mut self,
        place: &str,
        names: impl Iterator<Item = &'a String>,
        in_rust: fn(&str) -> String,
    ) {
        let mut seen = HashMap::new();
        for name in names {
            let own_name = in_rust(name);
            if own_name.is_empty() {
                let problem = format!("`{name}` has no letter or digit, so Rust cannot name it");
                self.report(place, &problem);
            } else if let Some(other) = seen.insert(own_name.clone(), name)
                && other != name
            {
                let problem = format!("`{other}` and `{name}` are both `{own_name}` in Rust");
                self.report(place, &problem);
            }
        }
    }

    /// An `enum` in a field is a type in both languages, named after its type and field.
    fn enums_of_fields(&mut self, objects: &[Object]) {
        let used = self.contract.uses.values().flatten();
        let data = self.contract.events.values().map(|event| &event.data);
        let types = self.contract.types.keys().chain(used).chain(data);
        let mut types: HashSet<_> = types.cloned().collect();
        for object in objects {
            for (field, definition) in object.fields {
                if definition.choices.is_none() {
                    continue;
                }
                let name = enum_name(object.name, field);
                if types.contains(&name) {
                    let place = format!("{}.{}", object.place, field.name);
                    let hint = "give this `enum` a name of its own";
                    self.report(&place, &format!("there is another type `{name}`; {hint}"));
                }
                types.insert(name);
            }
        }
    }
}
