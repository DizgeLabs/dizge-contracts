//! The `read.rs` of a package. It checks every record that Rust reads.

use indexmap::IndexMap;

use super::{REST, block, crate_of, package};
use crate::contract::Contract;
use crate::definition::{Definition, FieldName};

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
                code.extend(self.reader(name, fields, definition.open));
            }
        }
        for event in self.events.values() {
            if let Some(fields) = &event.fields {
                code.extend(self.reader(&event.data, fields, false));
            }
        }
        code.push(String::new());
        code.join("\n")
    }

    /// A second struct with the same fields. Serde fills it, but gives the first one back.
    fn reader(
        &self,
        name: &str,
        fields: &IndexMap<FieldName, Definition>,
        open: bool,
    ) -> Vec<String> {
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
        code.push(format!("checked! {{ {name} {name}_ }}"));
        code
    }
}
