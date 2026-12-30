//! The JSON Schema of a contract. It checks what a type of Rust or TypeScript cannot.

use indexmap::IndexMap;
use serde_json::{Map, Value, json};

use crate::contract::Contract;
use crate::definition::{Choices, Definition, FieldName, Values};
use crate::type_ref::TypeRef;

const UUID: &str = "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$";

/// At most microseconds, and always a time zone.
const TIMESTAMP: &str = r"^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$";

/// One character that is not white space. `\S` differs between languages.
const NOT_BLANK: &str =
    r"[^\u0009-\u000d\u001c-\u0020\u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]";

impl Contract {
    /// Has each type under `$defs`, and the data of each event.
    #[must_use]
    pub fn json_schema(&self) -> Value {
        let mut types = Map::new();
        for (name, definition) in &self.types {
            types.insert(name.clone(), self.definition(definition));
        }
        for event in self.events.values() {
            types.insert(event.data.clone(), self.object(&event.fields, false));
        }
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$comment": format!("Generated from contracts/{}. Do not edit.", self.name),
            "$defs": types,
        })
    }

    fn definition(&self, definition: &Definition) -> Value {
        let mut schema = if let Some(type_ref) = &definition.type_ref {
            self.type_ref(type_ref)
        } else if let Some(Choices(values)) = &definition.choices {
            json!({ "enum": values.keys().collect::<Vec<_>>() })
        } else if let Some(fields) = &definition.fields {
            self.object(fields, definition.open)
        } else {
            definition.schema.clone().unwrap_or_default()
        };

        let rules = self.rules(definition);
        let keys = [
            ("description", definition.doc.as_deref().map(Value::from)),
            ("pattern", definition.pattern.as_deref().map(Value::from)),
            ("minLength", definition.min_length.map(Value::from)),
            ("maxLength", definition.max_length.map(Value::from)),
            ("minimum", definition.min.map(Value::from)),
            ("maximum", definition.max.map(Value::from)),
            ("minItems", definition.min_items.map(Value::from)),
            ("maxItems", definition.max_items.map(Value::from)),
            ("allOf", (!rules.is_empty()).then_some(Value::from(rules))),
        ];
        for (key, value) in keys {
            if let (Some(value), Some(schema)) = (value, schema.as_object_mut()) {
                schema.insert(key.to_owned(), value);
            }
        }
        schema
    }

    fn type_ref(&self, type_ref: &TypeRef) -> Value {
        let mut schema = match type_ref.name.as_str() {
            "any" => json!({}),
            "uuid" => json!({ "type": "string", "pattern": UUID }),
            "timestamp" => json!({ "type": "string", "pattern": TIMESTAMP }),
            name @ ("string" | "integer" | "number" | "boolean" | "object") => {
                json!({ "type": name })
            }
            name => json!({ "$ref": self.place_of(name) }),
        };
        if type_ref.list {
            schema = json!({ "type": "array", "items": schema });
        }
        if type_ref.nullable {
            schema = json!({ "anyOf": [schema, { "type": "null" }] });
        }
        schema
    }

    /// A type of another contract is in the file of that contract.
    fn place_of(&self, name: &str) -> String {
        let mut uses = self.uses.iter();
        let owner = uses.find(|(_, names)| names.iter().any(|used| used == name));
        let file = owner.map_or(String::new(), |(owner, _)| format!("{owner}.json"));
        format!("{file}#/$defs/{name}")
    }

    fn object(&self, fields: &IndexMap<FieldName, Definition>, open: bool) -> Value {
        let mut properties = Map::new();
        let mut required = Vec::new();
        for (field, definition) in fields {
            properties.insert(field.name.clone(), self.definition(definition));
            if !field.optional {
                required.push(&field.name);
            }
        }
        json!({
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": open,
        })
    }

    /// The rules that JSON Schema has no keyword for.
    fn rules(&self, definition: &Definition) -> Vec<Value> {
        let mut rules = Vec::new();
        if definition.not_blank {
            rules.push(json!({ "pattern": NOT_BLANK }));
        }
        for (field, table) in &definition.when {
            for (Values(values), held) in table {
                let mut properties = Map::new();
                for (other, type_ref) in held {
                    let null = json!({ "type": "null" });
                    let schema = type_ref.as_ref().map_or(null, |held| self.type_ref(held));
                    properties.insert(other.clone(), schema);
                }
                rules.push(json!({
                    "if": { "properties": { field: { "enum": values } }, "required": [field] },
                    "then": { "properties": properties },
                }));
            }
        }
        let names = &definition.at_most_one;
        for (index, first) in names.iter().enumerate() {
            for second in &names[index + 1..] {
                let value = json!({ "not": { "type": "null" } });
                rules.push(json!({
                    "not": {
                        "properties": { first: value, second: value },
                        "required": [first, second],
                    },
                }));
            }
        }
        rules
    }
}
