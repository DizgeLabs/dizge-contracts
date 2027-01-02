//! The JSON Schema of a contract. It checks what a type of Rust or TypeScript cannot.

use serde_json::{Map, Value, json};

use crate::contract::Contract;
use crate::definition::{Choices, Definition, Fields, Held, Tag, Values};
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
            if let Some(fields) = &event.fields {
                types.insert(event.data.clone(), self.object(None, fields, false));
            }
        }
        json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "$comment": format!("Generated from contracts/{}. Do not edit.", self.name),
            "$defs": types,
        })
    }

    pub(crate) fn definition(&self, definition: &Definition) -> Value {
        let mut schema = if let Some(type_ref) = &definition.type_ref {
            self.type_ref(type_ref)
        } else if let Some(Choices(values)) = &definition.choices {
            json!({ "enum": values.keys().collect::<Vec<_>>() })
        } else if let Some(fields) = &definition.fields {
            self.object(definition.tag.as_ref(), fields, definition.open)
        } else if let Some(names) = &definition.one_of {
            self.one_of(names)
        } else {
            definition.schema.clone().unwrap_or_default()
        };

        let pattern = definition.pattern.as_deref();
        let form = definition.form.as_deref();
        let mut rules = self.rules(definition);
        if let (Some(pattern), Some(form)) = (pattern, form) {
            // The `description` next to the type is its `doc`, so this one has a place of its own.
            rules.push(json!({ "pattern": pattern, "description": form.trim_end() }));
        }
        let keys = [
            ("description", definition.doc.as_deref().map(Value::from)),
            (
                "pattern",
                pattern.filter(|_| form.is_none()).map(Value::from),
            ),
            ("minLength", definition.min_length.map(Value::from)),
            ("maxLength", definition.max_length.map(Value::from)),
            ("minimum", definition.min.map(Value::from)),
            ("maximum", definition.max.map(Value::from)),
            ("minItems", definition.min_items.map(Value::from)),
            ("maxItems", definition.max_items.map(Value::from)),
            (
                "uniqueItems",
                definition.unique.then_some(Value::from(true)),
            ),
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
            // The type that the code chooses checks this part.
            name if self.is_parameter(name) => json!({}),
            name => json!({ "$ref": self.place_of(name) }),
        };
        if type_ref.list {
            schema = json!({ "type": "array", "items": schema });
        }
        if type_ref.nullable {
            // An `anyOf` would say only that none of the two fits.
            schema = json!({ "if": { "type": "null" }, "else": schema });
        }
        schema
    }

    /// A type of another contract is in the file of that contract.
    fn place_of(&self, name: &str) -> String {
        let owner = self.owner_of(name);
        let file = owner.map_or(String::new(), |owner| format!("{owner}.json"));
        format!("{file}#/$defs/{name}")
    }

    fn object(&self, tag: Option<&Tag>, fields: &Fields, open: bool) -> Value {
        let mut properties = Map::new();
        let mut required = Vec::new();
        if let Some(Tag { field, value }) = tag {
            properties.insert(field.clone(), json!({ "const": value }));
            required.push(field);
        }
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

    /// Looks at the tag first, so it reports only the mistakes of the type that was meant.
    fn one_of(&self, names: &[String]) -> Value {
        let objects = self.objects_of(names);
        let tags = objects.iter().filter_map(|(_, object)| object.tag.as_ref());
        let field = tags.map(|tag| &*tag.field).next().unwrap_or_default();
        let mut required = vec![field];
        let mut values = Vec::new();
        let mut rules = Vec::new();
        for (name, object) in &objects {
            let mut is_it = json!({ "type": "object", "not": { "required": [field] } });
            if let Some(Tag { value, .. }) = &object.tag {
                let tag = json!({ field: { "const": value } });
                is_it = json!({ "type": "object", "properties": tag, "required": [field] });
                values.push(value);
            } else {
                required.clear();
            }
            rules.push(json!({ "if": is_it, "then": { "$ref": self.place_of(name) } }));
        }
        json!({
            "type": "object",
            "properties": { field: { "enum": values } },
            "required": required,
            "allOf": rules,
        })
    }

    /// The rules that JSON Schema has no keyword for.
    fn rules(&self, definition: &Definition) -> Vec<Value> {
        let mut rules = Vec::new();
        if definition.not_blank {
            rules.push(json!({ "pattern": NOT_BLANK }));
        }
        for (field, table) in &definition.when {
            let field_of = |name: &str| {
                let mut fields = definition.fields.iter().flatten();
                fields.find(|(field, _)| field.name == name)
            };
            let type_ref = field_of(field).and_then(|(_, field)| field.type_ref.as_ref());
            let nullable = type_ref.is_some_and(|type_ref| type_ref.nullable);
            let values = table.keys().flat_map(|Values(values)| values);
            let one_value = values.filter(|value| *value != "null").count() == 1;
            for (Values(values), held) in table {
                let mut properties = Map::new();
                // A field without `?` is required anyway.
                let mut required = Vec::new();
                for (other, held) in held {
                    let optional = field_of(other).is_some_and(|(field, _)| field.optional);
                    if optional && *held != Held::Absent {
                        required.push(other.as_str());
                    }
                    let schema = match held {
                        Held::Null => json!({ "type": "null" }),
                        Held::Absent => json!(false),
                        Held::Type(type_ref) => self.type_ref(type_ref),
                    };
                    properties.insert(other.clone(), schema);
                }
                let value = one_value_of(values, nullable, one_value);
                let mut then = json!({ "properties": properties });
                if !required.is_empty() {
                    then["required"] = json!(required);
                }
                rules.push(json!({
                    "if": { "properties": { field: value }, "required": [field] },
                    "then": then,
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

/// The values of a row. A table lists every value of its field, so a value that is alone next to null,
/// such as `uuid` for a `uuid | null`, stands for everything but null.
fn one_value_of(values: &[String], nullable: bool, one_value: bool) -> Value {
    let values = values.iter().map(|value| {
        if nullable && value == "null" {
            json!({ "type": "null" })
        } else if nullable && one_value {
            json!({ "not": { "type": "null" } })
        } else {
            json!({ "const": value })
        }
    });
    json!({ "anyOf": values.collect::<Vec<_>>() })
}
