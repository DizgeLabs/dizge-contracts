//! The rules of one type or field: which keys go together, and what they may say.

use regex::Regex;
use serde_json::{Map, Value, json};

use super::Check;
use crate::base::base_of;
use crate::definition::{Choices, Definition};

const SHORTHANDS: [&str; 8] = ["\\d", "\\D", "\\w", "\\W", "\\s", "\\S", "\\b", "\\B"];

impl Check<'_> {
    /// The rules of a type with a name of its own.
    pub fn named(&mut self, name: &str, definition: &Definition) {
        let Some(type_ref) = &definition.type_ref else {
            return;
        };
        if type_ref.nullable {
            self.report(name, "write `| null` where the type is used, not here");
        }
        let lost = base_of(self.contracts, self.contract, type_ref).is_none();
        if lost && self.is_type(&type_ref.name) {
            self.report(name, &format!("`{}` leads nowhere", type_ref.name));
        }
    }

    /// The rules of a type and of a field.
    pub fn rules(&mut self, place: &str, definition: &Definition) {
        let forms = [
            definition.type_ref.is_some(),
            definition.choices.is_some(),
            definition.fields.is_some(),
            definition.one_of.is_some(),
            definition.schema.is_some(),
        ];
        if forms.iter().filter(|written| **written).count() != 1 {
            self.report(
                place,
                "write one of `type`, `enum`, `fields`, `oneOf` and `schema`",
            );
            return;
        }
        self.keys(place, definition);
        self.limits(place, definition);
        self.pattern(place, definition);
        if let Some(names) = &definition.one_of {
            self.one_of(place, names);
        }
        if let Some(fields) = &definition.fields {
            self.tag(place, definition, fields);
            self.of(place, definition, fields);
            self.when(place, definition, fields);
            self.at_most_one(place, definition, fields);
        }
        if let Some(schema) = &definition.schema {
            let before = self.problems.len();
            self.schema(place, schema);
            if self.problems.len() == before {
                self.usable(place, schema);
            }
        }
        if let Some(Choices(values)) = &definition.choices
            && values.is_empty()
        {
            self.report(place, "`enum` has no values");
        }
    }

    fn keys(&mut self, place: &str, definition: &Definition) {
        let mut base = None;
        if let Some(type_ref) = &definition.type_ref {
            base = base_of(self.contracts, self.contract, type_ref);
            if base.is_none() {
                return;
            }
        }
        let is = |name| base.as_ref().is_some_and(|base| base.is(name));

        let text = [
            ("pattern", definition.pattern.is_some()),
            ("notBlank", definition.not_blank),
            ("minLength", definition.min_length.is_some()),
            ("maxLength", definition.max_length.is_some()),
        ];
        self.only_for("a string", is("string"), place, &text);

        let number = [
            ("min", definition.min.is_some()),
            ("max", definition.max.is_some()),
        ];
        let is_number = is("integer") || is("number");
        self.only_for("a number", is_number, place, &number);

        let list = [
            ("minItems", definition.min_items.is_some()),
            ("maxItems", definition.max_items.is_some()),
            ("unique", definition.unique),
        ];
        let is_list = base.as_ref().is_some_and(|base| base.lists > 0);
        self.only_for("a list", is_list, place, &list);

        let object = [
            ("tag", definition.tag.is_some()),
            ("of", definition.of.is_some()),
            ("when", !definition.when.is_empty()),
            ("atMostOne", !definition.at_most_one.is_empty()),
            ("open", definition.open),
        ];
        self.only_for("`fields`", definition.fields.is_some(), place, &object);
    }

    fn only_for(&mut self, kind: &str, fits: bool, place: &str, keys: &[(&str, bool)]) {
        for (key, written) in keys {
            if *written && !fits {
                self.report(place, &format!("`{key}` is only for {kind}"));
            }
        }
    }

    fn limits(&mut self, place: &str, definition: &Definition) {
        let number = reversed(definition.min, definition.max);
        let length = reversed(definition.min_length, definition.max_length);
        let items = reversed(definition.min_items, definition.max_items);
        let limits = [
            ("min", "max", number),
            ("minLength", "maxLength", length),
            ("minItems", "maxItems", items),
        ];
        for (low, high, reversed) in limits {
            if reversed {
                self.report(place, &format!("`{low}` is larger than `{high}`"));
            }
        }
    }

    /// Tries the examples, because a wrong pattern gives wrong code in every language.
    fn pattern(&mut self, place: &str, definition: &Definition) {
        let Some(pattern) = &definition.pattern else {
            if !definition.valid.is_empty() || !definition.invalid.is_empty() {
                self.report(place, "`valid` and `invalid` are examples of a `pattern`");
            }
            if definition.form.is_some() {
                self.report(place, "`form` says in words what a `pattern` asks for");
            }
            return;
        };
        let form = definition.form.as_deref().map(str::trim_end);
        if form.is_some_and(|form| form.is_empty() || form.contains('\n')) {
            self.report(place, "`form` is one line of text");
        }
        if SHORTHANDS.iter().any(|short| pattern.contains(short)) {
            self.report(place, "languages differ on `\\d`; write `[0-9]`, and so on");
        }
        let regex = match Regex::new(pattern) {
            Ok(regex) => regex,
            Err(error) => {
                let error = error.to_string();
                let reason = error.lines().last().unwrap_or_default();
                self.report(place, &format!("`pattern` is not readable: {reason}"));
                return;
            }
        };
        let examples = [
            ("valid", &definition.valid, true),
            ("invalid", &definition.invalid, false),
        ];
        for (key, texts, matches) in examples {
            if texts.is_empty() {
                self.report(place, &format!("`pattern` needs an example in `{key}`"));
            }
            for text in texts {
                if regex.is_match(text) != matches {
                    let verdict = if matches { "refuses" } else { "accepts" };
                    self.report(place, &format!("`pattern` {verdict} `{text}` of `{key}`"));
                }
            }
        }
    }

    /// Finds `$ref: "#/$defs/Name"` at any depth. Rust and TypeScript do not always
    /// agree on where the other references lead.
    fn schema(&mut self, place: &str, schema: &Value) {
        match schema {
            Value::Object(keys) => {
                for (key, value) in keys {
                    match (key.as_str(), value.as_str()) {
                        ("$ref", Some(target)) => self.schema_ref(place, target),
                        ("$dynamicRef" | "$recursiveRef", Some(_)) => {
                            self.report(place, &format!("write `$ref` instead of `{key}`"));
                        }
                        _ => {}
                    }
                    self.schema(place, value);
                }
            }
            Value::Array(items) => {
                for item in items {
                    self.schema(place, item);
                }
            }
            _ => {}
        }
    }

    /// Prepares the schema as the packages do when they read their first JSON.
    fn usable(&mut self, place: &str, schema: &Value) {
        let types = self.contract.types.keys();
        let types: Map<_, _> = types.map(|name| (name.clone(), json!(true))).collect();
        let whole = json!({ "$defs": types, "allOf": [schema] });
        if let Err(error) = jsonschema::validator_for(&whole) {
            let within = error.instance_path().to_string();
            let within = within.strip_prefix("/allOf/0").unwrap_or(&within);
            self.report(
                place,
                &format!("`schema` is not valid at `{within}`: {error}"),
            );
        }
    }

    fn schema_ref(&mut self, place: &str, target: &str) {
        let name = target.strip_prefix("#/$defs/");
        match name.filter(|name| self.contract.types.contains_key(*name)) {
            Some(name) => self.complete(place, name),
            None => self.report(place, &format!("`$ref: {target}` leads to no type")),
        }
    }
}

fn reversed<T: PartialOrd>(low: Option<T>, high: Option<T>) -> bool {
    low.zip(high).is_some_and(|(low, high)| low > high)
}
