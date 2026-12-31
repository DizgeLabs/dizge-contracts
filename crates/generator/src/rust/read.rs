//! The `read.rs` of a package. It checks every record that Rust reads.

use std::slice;

use super::{REST, block, crate_of, enum_name, package, variant_name};
use crate::contract::Contract;
use crate::definition::{Choices, Fields, Tag};

/// The part that is the same in every package.
const START: &str = include_str!("../../templates/rust/read.rs");

/// An absent field is `None`. A null is refused, unless the type allows it.
const OPTIONAL: &str = r#"#[serde(default, deserialize_with = "present")]"#;

/// Without it serde reads an absent field as null, when its type allows that.
const REQUIRED: &str = r#"#[serde(deserialize_with = "Deserialize::deserialize")]"#;

impl Contract {
    /// The `read.rs` of the package. `schema.json` is next to it.
    #[must_use]
    pub fn rust_reader(&self) -> String {
        let name = &self.name;
        let mut code = vec![
            format!("//! Generated from contracts/{name}. Do not edit."),
            START.to_owned(),
            format!("const FILE: &str = \"{name}.json\";\n"),
            "/// The JSON Schema of this contract and of each one it uses, by file name."
                .to_owned(),
            "pub fn schemas() -> BTreeMap<&'static str, &'static str> {".to_owned(),
            "    let mut schemas = BTreeMap::from([(FILE, include_str!(\"schema.json\"))]);"
                .to_owned(),
        ];
        for other in self.uses.keys() {
            let other = crate_of(&package(other));
            code.push(format!("    schemas.extend({other}::schemas());"));
        }
        code.push("    schemas\n}".to_owned());

        for (name, definition) in &self.types {
            if let Some(fields) = &definition.fields {
                let tag = definition.tag.as_ref();
                code.extend(self.reader(name, tag, fields, definition.open));
            } else if let Some(names) = &definition.one_of {
                code.extend(self.union_reader(name, names));
            } else if let Some(choices) = &definition.choices {
                code.extend(enum_reader(name, choices));
            }
        }
        for event in self.events.values() {
            if let Some(fields) = &event.fields {
                code.extend(self.reader(&event.data, None, fields, false));
            }
        }
        code.push(String::new());
        code.join("\n")
    }

    /// A second struct with the same fields. Serde fills it, but gives the first one back.
    /// Ends with a reader for each field that writes its own values.
    fn reader(&self, name: &str, tag: Option<&Tag>, fields: &Fields, open: bool) -> Vec<String> {
        let mut lines = Vec::new();
        for (field, definition) in fields {
            let attribute = if field.optional { OPTIONAL } else { REQUIRED };
            lines.push(attribute.to_owned());
            lines.extend(self.rust_field(name, field, definition));
        }
        if open {
            lines.extend(REST.map(str::to_owned));
        }

        let strict = if open { "" } else { ", deny_unknown_fields" };
        let mut code = vec![
            "\n#[derive(Deserialize)]".to_owned(),
            format!("#[serde(remote = \"{name}\"{strict})]"),
        ];
        code.extend(block(&format!("struct {name}_"), &lines));
        code.push(match tag {
            Some(tag) => format!("tagged! {{ {name} {name}_ {:?} }}", tag.field),
            None => format!("checked! {{ {name} {name}_ }}"),
        });
        for (field, definition) in fields {
            if let Some(choices) = &definition.choices {
                code.extend(enum_reader(&enum_name(name, field), choices));
            }
        }
        code
    }

    /// Says for each value of the tag which variant it is. A union in it has several values.
    fn union_reader(&self, name: &str, names: &[String]) -> Vec<String> {
        let objects = self.objects_of(names);
        let mut tags = objects.iter().filter_map(|(_, object)| object.tag.as_ref());
        let field = tags.next().map_or("", |tag| &tag.field);

        let mut lines = vec![format!("{name} {field:?}:")];
        for variant in names {
            let objects = self.objects_of(slice::from_ref(variant)).into_iter();
            let values = objects.map(|(_, object)| match &object.tag {
                Some(tag) => format!("Some({:?})", tag.value),
                None => "None".to_owned(),
            });
            let values: Vec<_> = values.collect();
            lines.push(format!("{} => {variant},", values.join(" | ")));
        }
        let mut code = vec![String::new()];
        code.extend(block("one_of!", &lines));
        code
    }
}

/// Says for each value which variant it is.
fn enum_reader(name: &str, Choices(values): &Choices) -> Vec<String> {
    let mut lines = vec![format!("{name}:")];
    for value in values.keys() {
        lines.push(format!("{value:?} => {},", variant_name(value)));
    }
    let mut code = vec![String::new()];
    code.extend(block("text!", &lines));
    code
}
