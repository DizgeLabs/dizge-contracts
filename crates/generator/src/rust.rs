//! The Rust package of a contract.

mod api;
mod read;

use std::collections::HashSet;

use heck::{ToShoutySnakeCase, ToSnakeCase, ToUpperCamelCase};
use serde_json::Value;

use crate::contract::{Contract, Contracts};
use crate::definition::{Choices, Definition, FieldName, Fields, Tag};
use crate::type_ref::TypeRef;

const KEYWORDS: &str = "Self abstract as async await become box break const continue crate do dyn \
    else enum extern false final fn for gen if impl in let loop macro match mod move mut override \
    priv pub ref return self static struct super trait true try type typeof unsafe unsized use \
    virtual where while yield";

/// The `Cargo.toml` of a package, with a gap for each name in braces.
const MANIFEST: &str = include_str!("../templates/rust/manifest.toml");

/// The page of a package on crates.io.
const README: &str = include_str!("../templates/rust/readme.md");

/// The fields that an open object has besides its own.
const REST: &str = "pub rest: serde_json::Map<String, serde_json::Value>,";

/// Serde only writes the types. `read.rs` reads them, and looks at `rest` before it is written.
const DERIVES: &str = "#[derive(Debug, Clone, PartialEq, serde::Serialize)]";

impl Contract {
    /// The `Cargo.toml` of the package.
    #[must_use]
    pub fn rust_manifest(&self, contracts: &Contracts) -> String {
        let mut dependencies = String::new();
        if !(self.operations.is_empty() && self.errors.is_empty()) {
            dependencies.push_str("dizge-contract-types.workspace = true\n");
        }
        for other in self.uses.keys().filter_map(|name| contracts.get(name)) {
            let (name, version) = (&other.name, &other.version);
            let source = format!(r#"{{ path = "../{name}", version = "{version}" }}"#);
            dependencies.extend([&package(name), " = ", &source, "\n"]);
        }

        let Contract { name, version, .. } = self;
        let publish = if self.publish {
            ""
        } else {
            "publish = false\n"
        };
        MANIFEST
            .replace("{name}", name)
            .replace("{package}", &package(name))
            .replace("{version}", &version.to_string())
            .replace("{description}", &Value::from(self.summary()).to_string())
            .replace("{publish}\n", publish)
            .replace("{dependencies}\n", &dependencies)
    }

    /// The `README.md` of the package. Its links work outside of the repository.
    #[must_use]
    pub fn rust_readme(&self) -> String {
        README
            .replace("{name}", &self.name)
            .replace("{package}", &package(&self.name))
            .replace("{doc}", &self.summary())
    }

    /// The `doc`, or a sentence in its place.
    fn summary(&self) -> String {
        let doc = self.doc.as_deref().map(|doc| doc.trim_end().to_owned());
        doc.unwrap_or_else(|| format!("The types of the contract {}", self.name))
    }

    /// The `lib.rs` of the package.
    #[must_use]
    pub fn rust_types(&self) -> String {
        let mut code = vec![format!(
            "// Generated from contracts/{}. Do not edit.\n",
            self.name
        )];
        let summary = self.summary();
        let lines = summary.lines().map(|line| format!("//! {line}"));
        code.extend(lines.map(|line| line.trim_end().to_owned()));
        code.extend([
            String::new(),
            "#![allow(clippy::all, clippy::pedantic, rustdoc::all)]".to_owned(),
            "\nmod read;\n\npub use read::schemas;".to_owned(),
        ]);
        for (name, definition) in &self.types {
            code.push(String::new());
            code.extend(docs(definition.doc.as_deref()));
            if let Some(fields) = &definition.fields {
                let tag = definition.tag.as_ref();
                code.extend(self.rust_struct(name, tag, fields, definition.open));
            } else if let Some(names) = &definition.one_of {
                code.extend(rust_union(name, names));
            } else if let Some(choices) = &definition.choices {
                code.extend(rust_enum(name, choices));
            } else {
                code.push(format!(
                    "pub type {name} = {};",
                    self.rust_type(definition, None)
                ));
            }
        }
        for (name, event) in &self.events {
            if let Some(fields) = &event.fields {
                code.push(String::new());
                code.extend(docs(event.doc.as_deref()));
                code.extend(self.rust_struct(&event.data, None, fields, false));
            }
            code.extend(api::event(name, event));
        }
        code.extend(self.rust_operations());
        code.extend(self.rust_errors());
        code.extend(self.rust_headers());
        code.push(String::new());
        code.join("\n")
    }

    /// Ends with an enum for each field that writes its own values.
    fn rust_struct(
        &self,
        name: &str,
        tag: Option<&Tag>,
        fields: &Fields,
        open: bool,
    ) -> Vec<String> {
        let mut lines = Vec::new();
        let mut enums = Vec::new();
        for (field, definition) in fields {
            lines.extend(docs(definition.doc.as_deref()));
            if field.optional {
                let absent = r#"#[serde(skip_serializing_if = "Option::is_none")]"#;
                lines.push(absent.to_owned());
            }
            lines.extend(self.rust_field(name, field, definition));
            if let Some(choices) = &definition.choices {
                enums.push(String::new());
                enums.extend(rust_enum(&enum_name(name, field), choices));
            }
        }
        if open {
            lines.push("/// The fields that the contract does not name.".to_owned());
            lines.push(format!(
                "#[serde(flatten, serialize_with = \"read::rest_of_{name}\")]"
            ));
            lines.push(REST.to_owned());
        }

        let mut code = vec![DERIVES.to_owned()];
        if let Some(Tag { field, value }) = tag {
            code.push(format!("#[serde(tag = {field:?}, rename = {value:?})]"));
        }
        code.extend(block(
            &format!("pub struct {name}{}", self.parameter(name)),
            &lines,
        ));
        code.extend(enums);
        code
    }

    /// The name and the type of a field.
    fn rust_field(&self, owner: &str, field: &FieldName, definition: &Definition) -> Vec<String> {
        let mut held = self.rust_type(definition, Some(owner));
        if definition.choices.is_some() {
            held = enum_name(owner, field);
        }
        if field.optional {
            held = format!("Option<{held}>");
        }
        let own_name = field_name(&field.name);
        let mut lines = Vec::from_iter(rename(&field.name, &own_name));
        lines.push(format!("pub {own_name}: {held},"));
        lines
    }

    /// What an alias or a field of `owner` holds. A raw JSON Schema may hold anything.
    fn rust_type(&self, definition: &Definition, owner: Option<&str>) -> String {
        let Some(TypeRef {
            name,
            list,
            nullable,
        }) = &definition.type_ref
        else {
            return "serde_json::Value".to_owned();
        };
        let mut held = match name.as_str() {
            "string" | "uuid" | "timestamp" => "String".to_owned(),
            "integer" => "i64".to_owned(),
            "number" => "f64".to_owned(),
            "boolean" => "bool".to_owned(),
            "object" => "serde_json::Map<String, serde_json::Value>".to_owned(),
            "any" => "serde_json::Value".to_owned(),
            name => match self.owner_of(name) {
                Some(owner) => format!("{}::{name}", crate_of(&package(owner))),
                None => name.to_owned(),
            },
        };
        if *list {
            held = format!("Vec<{held}>");
        } else if owner.is_some_and(|owner| self.holds(name, owner)) {
            held = format!("Box<{held}>");
        }
        if *nullable {
            held = format!("Option<{held}>");
        }
        held
    }

    /// Whether a value of the type `name` has one of the type `part` in it. Rust needs a `Box` where a
    /// type holds itself. A list is as good as a box.
    fn holds(&self, name: &str, part: &str) -> bool {
        let mut seen = HashSet::new();
        let mut next = vec![name];
        while let Some(name) = next.pop() {
            if name == part {
                return true;
            }
            let Some(definition) = self.types.get(name) else {
                continue;
            };
            if !seen.insert(name) {
                continue;
            }
            next.extend(definition.one_of.iter().flatten().map(String::as_str));
            let fields = definition.fields.iter().flat_map(|fields| fields.values());
            let held = fields.chain([definition]);
            let held = held.filter_map(|definition| definition.type_ref.as_ref());
            next.extend(
                held.filter(|held| !held.list)
                    .map(|held| held.name.as_str()),
            );
        }
        false
    }
}

/// The enum of a field that writes its own values.
pub(crate) fn enum_name(owner: &str, field: &FieldName) -> String {
    format!("{owner}{}", field.name.to_upper_camel_case())
}

pub(crate) fn package(contract: &str) -> String {
    format!("dizge-contracts-{contract}")
}

/// Rust code writes the name of a package with `_`.
pub(crate) fn crate_of(package: &str) -> String {
    package.replace('-', "_")
}

fn rust_enum(name: &str, Choices(values): &Choices) -> Vec<String> {
    let mut lines = Vec::new();
    for (value, doc) in values {
        let variant = variant_name(value);
        lines.extend(docs(doc.as_deref()));
        lines.extend(rename(value, &variant));
        lines.push(format!("{variant},"));
    }
    let derives = "Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize";
    let mut code = vec![format!("#[derive({derives})]")];
    code.extend(block(&format!("pub enum {name}"), &lines));
    code
}

/// An enum with a variant for each type. It is written as the type it holds.
fn rust_union(name: &str, names: &[String]) -> Vec<String> {
    let lines: Vec<_> = names
        .iter()
        .map(|name| format!("{name}({name}),"))
        .collect();
    let mut code = vec![DERIVES.to_owned(), "#[serde(untagged)]".to_owned()];
    code.extend(block(&format!("pub enum {name}"), &lines));
    code
}

pub(crate) fn block(start: &str, lines: &[String]) -> Vec<String> {
    if lines.is_empty() {
        return vec![format!("{start} {{}}")];
    }
    let mut code = vec![format!("{start} {{")];
    let lines = lines.iter().map(|line| format!("    {line}"));
    code.extend(lines.map(|line| line.trim_end().to_owned()));
    code.push("}".to_owned());
    code
}

/// A block with the `;` that ends a constant.
pub(crate) fn constant(start: &str, lines: &[String]) -> Vec<String> {
    let mut code = block(start, lines);
    if let Some(end) = code.last_mut() {
        end.push(';');
    }
    code
}

fn docs(doc: Option<&str>) -> Vec<String> {
    let lines = doc.unwrap_or_default().lines();
    lines
        .map(|line| format!("/// {line}").trim_end().to_owned())
        .collect()
}

/// Tells serde the name in JSON when Rust writes it another way.
fn rename(name: &str, own_name: &str) -> Option<String> {
    (name != own_name).then(|| format!("#[serde(rename = {name:?})]"))
}

pub(crate) fn field_name(name: &str) -> String {
    rust_name(name.to_snake_case())
}

pub(crate) fn variant_name(value: &str) -> String {
    rust_name(value.to_upper_camel_case())
}

/// The constant of an operation.
pub(crate) fn constant_name(operation: &str) -> String {
    operation.to_shouty_snake_case()
}

/// `type` is a word of Rust itself, so a field of that name is `type_`. The value `2` is `_2`.
fn rust_name(mut name: String) -> String {
    if name.starts_with(|first: char| first.is_ascii_digit()) {
        name.insert(0, '_');
    }
    if KEYWORDS.split_whitespace().any(|keyword| keyword == name) {
        name.push('_');
    }
    name
}
