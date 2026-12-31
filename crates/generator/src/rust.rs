//! The Rust package of a contract.

use heck::{ToSnakeCase, ToUpperCamelCase};
use indexmap::IndexMap;

use crate::contract::{Contract, Contracts};
use crate::definition::{Choices, Definition, FieldName};
use crate::type_ref::TypeRef;

const KEYWORDS: &str = "Self abstract as async await become box break const continue crate do dyn \
    else enum extern false final fn for gen if impl in let loop macro match mod move mut override \
    priv pub ref return self static struct super trait true try type typeof unsafe unsized use \
    virtual where while yield";

/// Leaves an absent field out, and refuses a null that the type does not allow.
const OPTIONAL: [&str; 2] = [
    r#"#[serde(default, skip_serializing_if = "Option::is_none")]"#,
    r#"#[serde(deserialize_with = "crate::present")]"#,
];

/// Without it serde reads an absent field as null.
const NULLABLE: &str = r#"#[serde(deserialize_with = "serde::Deserialize::deserialize")]"#;

/// Each package gets its own copy, so no package is needed only for this.
const PRESENT: &str = "
/// Reads an optional field that is there, so `null` is only fine when its type allows it.
fn present<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}";

impl Contract {
    /// The `Cargo.toml` of the package.
    #[must_use]
    pub fn rust_manifest(&self, contracts: &Contracts) -> String {
        let code = self.rust_types();
        let mut dependencies = String::new();
        let mut add = |package: &str, source: &str| {
            // Cargo warns about a dependency that the code does not use.
            if code.contains(&format!("{}::", crate_of(package))) {
                dependencies.extend([package, " = ", source, "\n"]);
            }
        };
        for other in self.uses.keys().filter_map(|name| contracts.get(name)) {
            let (name, version) = (&other.name, &other.version);
            let source = format!(r#"{{ path = "../{name}", version = "{version}" }}"#);
            add(&package(name), &source);
        }
        add("serde", r#"{ version = "1", features = ["derive"] }"#);
        add("serde_json", r#""1""#);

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
{dependencies}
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
        for event in self.events.values() {
            code.push(String::new());
            code.extend(self.rust_struct(&event.data, &event.fields, false));
        }
        if code.iter().any(|line| line.contains("crate::present")) {
            code.push(PRESENT.to_owned());
        }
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
            let mut held = self.rust_type(definition);
            if let Some(choices) = &definition.choices {
                held = format!("{name}{}", field.name.to_upper_camel_case());
                enums.push(String::new());
                enums.extend(rust_enum(&held, choices));
            }
            let nullable = definition
                .type_ref
                .as_ref()
                .is_some_and(|written| written.nullable);
            let own_name = rust_name(field.name.to_snake_case());

            lines.extend(docs(definition.doc.as_deref()));
            lines.extend(rename(&field.name, &own_name));
            if field.optional {
                held = format!("Option<{held}>");
                lines.extend(OPTIONAL.map(str::to_owned));
            } else if nullable {
                lines.push(NULLABLE.to_owned());
            }
            lines.push(format!("pub {own_name}: {held},"));
        }
        if open {
            lines.push("/// The fields that the contract does not name.".to_owned());
            lines.push("#[serde(flatten)]".to_owned());
            lines.push("pub rest: serde_json::Map<String, serde_json::Value>,".to_owned());
        }

        let derives = "Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize";
        let mut code = vec![format!("#[derive({derives})]")];
        if !open {
            code.push("#[serde(deny_unknown_fields)]".to_owned());
        }
        code.extend(block(&format!("pub struct {name}"), &lines));
        code.extend(enums);
        code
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

fn package(contract: &str) -> String {
    format!("dizge-contracts-{contract}")
}

/// Rust code writes the name of a package with `_`.
fn crate_of(package: &str) -> String {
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

fn block(start: &str, lines: &[String]) -> Vec<String> {
    if lines.is_empty() {
        return vec![format!("{start} {{}}")];
    }
    let mut code = vec![format!("{start} {{")];
    code.extend(lines.iter().map(|line| format!("    {line}")));
    code.push("}".to_owned());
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
