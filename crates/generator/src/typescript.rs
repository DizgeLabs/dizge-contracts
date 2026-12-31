//! The TypeScript package of a contract.

mod api;
mod read;

use serde_json::{Map, json};

use crate::contract::Contract;
use crate::definition::{Choices, Definition, Fields, Tag};
use crate::rust::{block, enum_name, package};
use crate::type_ref::TypeRef;

impl Contract {
    /// The `package.json` of the package.
    #[must_use]
    pub fn typescript_manifest(&self) -> String {
        let name = &self.name;
        let mut dependencies = Map::new();
        dependencies.insert("ajv".to_owned(), json!("^8.21.0"));
        for other in self.uses.keys() {
            dependencies.insert(package(other), json!("workspace:^"));
        }
        let manifest = json!({
            "//": format!("Generated from contracts/{name}. Do not edit."),
            "name": package(name),
            "version": self.version.to_string(),
            "description": format!("The types of the contract {name}"),
            "license": "MIT",
            "private": true,
            "type": "module",
            "exports": { "types": "./index.d.ts", "default": "./index.js" },
            "files": ["index.d.ts", "index.js", "schema.js"],
            "dependencies": dependencies,
        });
        format!("{manifest:#}\n")
    }

    /// The `index.d.ts` of the package. It has no code, only what TypeScript needs to know.
    #[must_use]
    pub fn typescript_types(&self) -> String {
        let mut code = vec![format!(
            "// Generated from contracts/{}. Do not edit.",
            self.name
        )];
        for (name, definition) in &self.types {
            code.push(String::new());
            code.extend(docs(definition.doc.as_deref()));
            if let Some(fields) = &definition.fields {
                let tag = definition.tag.as_ref();
                code.extend(self.interface(name, tag, fields, definition.open));
            } else if let Some(names) = &definition.one_of {
                code.push(format!("export type {name} ="));
                code.extend(names.iter().map(|name| format!("    | {name}")));
                end(&mut code);
            } else if let Some(choices) = &definition.choices {
                code.extend(union(name, choices));
            } else {
                let held = self.typescript_type(definition);
                code.push(format!("export type {name} = {held};"));
            }
        }
        for event in self.events.values() {
            if let Some(fields) = &event.fields {
                code.push(String::new());
                code.extend(self.interface(&event.data, None, fields, false));
            }
        }

        code.push(
            "\n// Each returns the value, or throws an error that names every problem.".to_owned(),
        );
        for name in self.type_names() {
            // The reader does not know the `T`, so it does not promise one.
            let of = if self.parameter(name).is_empty() {
                ""
            } else {
                "<unknown>"
            };
            code.push(format!(
                "export function read{name}(value: unknown): {name}{of};"
            ));
        }
        code.extend(self.typescript_api(true));
        code.push(
            "\n/** The JSON Schema of this contract and of each one it uses, by file name. */"
                .to_owned(),
        );
        code.push("export const schemas: { [file: string]: object };\n".to_owned());
        code.join("\n")
    }

    /// Every type that has a place of its own in the JSON Schema.
    fn type_names(&self) -> impl Iterator<Item = &String> {
        let events = self.events.values().filter(|event| event.fields.is_some());
        self.types.keys().chain(events.map(|event| &event.data))
    }

    /// Ends with a union for each field that writes its own values.
    fn interface(&self, name: &str, tag: Option<&Tag>, fields: &Fields, open: bool) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(Tag { field, value }) = tag {
            lines.push(format!("{}: {value:?};", key(field)));
        }
        let mut unions = Vec::new();
        for (field, definition) in fields {
            let mut held = self.typescript_type(definition);
            if let Some(choices) = &definition.choices {
                held = enum_name(name, field);
                unions.push(String::new());
                unions.extend(union(&held, choices));
            }
            let key = key(&field.name);
            let mark = if field.optional { "?" } else { "" };
            lines.extend(docs(definition.doc.as_deref()));
            lines.push(format!("{key}{mark}: {held};"));
        }
        if open {
            lines.push("/** The fields that the contract does not name. */".to_owned());
            lines.push("[key: string]: unknown;".to_owned());
        }
        let mut code = block(
            &format!("export interface {name}{}", self.parameter(name)),
            &lines,
        );
        code.extend(unions);
        code
    }

    /// What a field or an alias holds. A raw JSON Schema may hold anything.
    fn typescript_type(&self, definition: &Definition) -> String {
        let Some(TypeRef {
            name,
            list,
            nullable,
        }) = &definition.type_ref
        else {
            return "unknown".to_owned();
        };
        let mut held = match name.as_str() {
            "string" | "uuid" | "timestamp" => "string".to_owned(),
            "integer" | "number" => "number".to_owned(),
            "boolean" => "boolean".to_owned(),
            "object" => "{ [key: string]: unknown }".to_owned(),
            "any" => "unknown".to_owned(),
            name => match self.owner_of(name) {
                Some(owner) => format!("import({:?}).{name}", package(owner)),
                None => name.to_owned(),
            },
        };
        if *list {
            held.push_str("[]");
        }
        if *nullable {
            held.push_str(" | null");
        }
        held
    }
}

fn union(name: &str, Choices(values): &Choices) -> Vec<String> {
    let mut code = vec![format!("export type {name} =")];
    for (value, doc) in values {
        let docs = docs(doc.as_deref());
        code.extend(docs.iter().map(|line| format!("    {line}")));
        code.push(format!("    | {value:?}"));
    }
    end(&mut code);
    code
}

/// Puts the `;` after the last line of a type.
fn end(code: &mut [String]) {
    if let Some(last) = code.last_mut() {
        last.push(';');
    }
}

fn docs(doc: Option<&str>) -> Vec<String> {
    // A cron such as `*/5` would end the comment.
    let text = doc.unwrap_or_default().replace("*/", "*\\/");
    if text.is_empty() {
        return Vec::new();
    }
    let comment = format!("/** {} */", text.trim_end().replace('\n', "\n * "));
    comment
        .lines()
        .map(|line| line.trim_end().to_owned())
        .collect()
}

/// A name such as `x-size` needs quotes.
fn key(name: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    if name.chars().all(plain) && !name.starts_with(|c: char| c.is_ascii_digit()) {
        return name.to_owned();
    }
    format!("{name:?}")
}
