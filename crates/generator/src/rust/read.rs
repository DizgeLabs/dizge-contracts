//! The `read.rs` of a package. It checks every record that Rust reads.

use indexmap::IndexMap;

use super::{REST, block, crate_of, package};
use crate::contract::Contract;
use crate::definition::{Definition, FieldName};

/// The part that is the same in every package.
const START: &str = r#"//! Reads each type, then checks it with its JSON Schema.

#![allow(non_camel_case_types, unused)]

use std::collections::BTreeMap;
use std::sync::LazyLock;

use jsonschema::{Registry, Validator};
use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, forward_to_deserialize_any};
use serde_json::{Value, json};

use super::*;

static SCHEMAS: LazyLock<Registry> = LazyLock::new(|| {
    let schemas = schemas().into_iter().map(|(file, text)| {
        let schema: Value = serde_json::from_str(text).expect("the schema is JSON");
        (format!("json-schema:///{file}"), schema)
    });
    let registry = Registry::new().extend(schemas);
    let registry = registry.and_then(|registry| registry.prepare());
    registry.expect("the schemas are valid")
});

fn validator(name: &str) -> Validator {
    let place = format!("json-schema:///{FILE}#/$defs/{name}");
    let options = jsonschema::options().with_registry(&SCHEMAS);
    let validator = options.build(&json!({ "$ref": place }));
    validator.expect("the schema is valid")
}

fn check(validator: &Validator, record: &impl Serialize) -> Result<(), String> {
    let record = serde_json::to_value(record).map_err(|error| error.to_string())?;
    let problems = validator.iter_errors(&record);
    let problems: Vec<_> = problems
        .map(|problem| format!("{}: {problem}", problem.instance_path()))
        .collect();
    if problems.is_empty() {
        return Ok(());
    }
    Err(problems.join("\n"))
}

/// Reads an optional field that is there, so `null` is only fine when its type allows it.
fn present<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// Serde also reads an object from a list of its values. This refuses the list.
struct Object<D>(D);

impl<'de, D: Deserializer<'de>> Deserializer<'de> for Object<D> {
    type Error = D::Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.0.deserialize_map(visitor)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes byte_buf option unit
        unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any
    }
}

macro_rules! checked {
    ($type:ident $fields:ident) => {
        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                static VALIDATOR: LazyLock<Validator> =
                    LazyLock::new(|| validator(stringify!($type)));
                let record = $fields::deserialize(Object(deserializer))?;
                check(&VALIDATOR, &record).map_err(D::Error::custom)?;
                Ok(record)
            }
        }
    };
}
"#;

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
            code.extend(self.reader(&event.data, &event.fields, false));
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
