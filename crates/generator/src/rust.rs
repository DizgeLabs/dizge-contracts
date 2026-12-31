//! The Rust package of a contract.

mod api;
mod read;

use heck::{ToSnakeCase, ToUpperCamelCase};
use indexmap::IndexMap;

use crate::contract::{Contract, Contracts};
use crate::definition::{Choices, Definition, FieldName};
use crate::type_ref::TypeRef;

const KEYWORDS: &str = "Self abstract as async await become box break const continue crate do dyn \
    else enum extern false final fn for gen if impl in let loop macro match mod move mut override \
    priv pub ref return self static struct super trait true try type typeof unsafe unsized use \
    virtual where while yield";

/// The fields that an open object has besides its own.
const REST: [&str; 2] = [
    "#[serde(flatten)]",
    "pub rest: serde_json::Map<String, serde_json::Value>,",
];

impl Contract {
    /// The `Cargo.toml` of the package.
    #[must_use]
    pub fn rust_manifest(&self, contracts: &Contracts) -> String {
        let mut dependencies = String::new();
        for other in self.uses.keys().filter_map(|name| contracts.get(name)) {
            let (name, version) = (&other.name, &other.version);
            let source = format!(r#"{{ path = "../{name}", version = "{version}" }}"#);
            dependencies.extend([&package(name), " = ", &source, "\n"]);
        }

        let Contract { name, version, .. } = self;
        let package = package(name);
        format!(
            r#"# Generated from contracts/{name}. Do not edit.

[package]
name = "{package}"
version = "{version}"
description = "The types of the contract {name}"
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[dependencies]
{dependencies}jsonschema = {{ version = "0.68", default-features = false }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"

[lints]
workspace = true
"#
        )
    }

    /// The `lib.rs` of the package.
    #[must_use]
    pub fn rust_types(&self) -> String {
        let mut code = vec![
            format!("//! Generated from contracts/{}. Do not edit.", self.name),
            String::new(),
            "#![allow(clippy::all, clippy::pedantic, rustdoc::all)]".to_owned(),
            "\nmod read;\n\npub use read::schemas;".to_owned(),
        ];
        for (name, definition) in &self.types {
            code.push(String::new());
            code.extend(docs(definition.doc.as_deref()));
            if let Some(fields) = &definition.fields {
                code.extend(self.rust_struct(name, fields, definition.open));
            } else if let Some(choices) = &definition.choices {
                code.extend(rust_enum(name, choices));
            } else {
                code.push(format!("pub type {name} = {};", self.rust_type(definition)));
            }
        }
        for (name, event) in &self.events {
            code.push(String::new());
            code.extend(docs(event.doc.as_deref()));
            code.extend(self.rust_struct(&event.data, &event.fields, false));
            code.push(api::event(name, event));
        }
        code.extend(self.rust_operations());
        code.extend(self.rust_errors());
        code.push(String::new());
        code.join("\n")
    }

    /// Ends with an enum for each field that writes its own values.
    fn rust_struct(
        &self,
        name: &str,
        fields: &IndexMap<FieldName, Definition>,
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
            lines.extend(REST.map(str::to_owned));
        }

        let mut code = vec!["#[derive(Debug, Clone, PartialEq, serde::Serialize)]".to_owned()];
        code.extend(block(&format!("pub struct {name}"), &lines));
        code.extend(enums);
        code
    }

    /// The name and the type of a field.
    fn rust_field(&self, owner: &str, field: &FieldName, definition: &Definition) -> Vec<String> {
        let mut held = self.rust_type(definition);
        if definition.choices.is_some() {
            held = enum_name(owner, field);
        }
        if field.optional {
            held = format!("Option<{held}>");
        }
        let own_name = rust_name(field.name.to_snake_case());
        let mut lines = Vec::from_iter(rename(&field.name, &own_name));
        lines.push(format!("pub {own_name}: {held},"));
        lines
    }

    /// What a field or an alias holds. A raw JSON Schema may hold anything.
    fn rust_type(&self, definition: &Definition) -> String {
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
        }
        if *nullable {
            held = format!("Option<{held}>");
        }
        held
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
        let variant = rust_name(value.to_upper_camel_case());
        lines.extend(docs(doc.as_deref()));
        lines.extend(rename(value, &variant));
        lines.push(format!("{variant},"));
    }
    let derives = "Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize";
    let mut code = vec![format!("#[derive({derives})]")];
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

/// `type` is a word of Rust itself, so a field of that name is `type_`.
fn rust_name(mut name: String) -> String {
    if KEYWORDS.split_whitespace().any(|keyword| keyword == name) {
        name.push('_');
    }
    name
}
