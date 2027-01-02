//! The made-up contracts of `tests/sample`. The packages generated from them have tests of their own.

use std::collections::BTreeMap;
use std::path::Path;

use dizge_contracts_generator::{
    Choices, Contract, Definition, Envelope, Event, FieldName, Fields, Header, Held, Language,
    Method, Operation, TypeRef, Values, read_contracts,
};

pub const SAMPLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/sample");

/// Each part of the notation, and whether the sample has it.
///
/// The structs are taken apart without `..`, so a new part does not compile until it is here.
#[derive(Default)]
struct Parts(BTreeMap<&'static str, bool>);

impl Parts {
    fn add(&mut self, parts: &[(&'static str, bool)]) {
        for (part, written) in parts {
            *self.0.entry(part).or_default() |= written;
        }
    }

    fn contract(&mut self, contract: &Contract) {
        let Contract {
            name: _,
            version: _,
            doc,
            languages,
            publish,
            uses,
            types,
            operations,
            events,
            errors,
            headers,
        } = contract;
        self.add(&[
            ("doc of a contract", doc.is_some()),
            ("rust", languages.contains(&Language::Rust)),
            ("typescript", languages.contains(&Language::TypeScript)),
            ("publish: false", !publish),
            ("use", !uses.is_empty()),
        ]);
        for definition in types.values() {
            self.definition(definition);
        }
        for operation in operations.values() {
            self.operation(operation);
        }
        for event in events.values() {
            self.event(event);
        }
        for Choices(codes) in errors.values() {
            self.add(&[
                ("error code", codes.values().any(Option::is_none)),
                ("doc of an error code", codes.values().any(Option::is_some)),
            ]);
        }
        for Header { type_ref: _, doc } in headers.values() {
            self.add(&[
                ("header", doc.is_none()),
                ("doc of a header", doc.is_some()),
            ]);
        }
    }

    fn definition(&mut self, definition: &Definition) {
        let Definition {
            doc,
            type_ref,
            pattern,
            form,
            valid,
            invalid,
            not_blank,
            min,
            max,
            min_length,
            max_length,
            min_items,
            max_items,
            unique,
            choices,
            one_of,
            tag,
            of,
            fields,
            when,
            at_most_one,
            open,
            schema,
        } = definition;
        self.add(&[
            ("doc", doc.is_some()),
            ("pattern", pattern.is_some()),
            ("form", form.is_some()),
            ("valid", !valid.is_empty()),
            ("invalid", !invalid.is_empty()),
            ("notBlank", *not_blank),
            ("min", min.is_some()),
            ("max", max.is_some()),
            ("minLength", min_length.is_some()),
            ("maxLength", max_length.is_some()),
            ("minItems", min_items.is_some()),
            ("maxItems", max_items.is_some()),
            ("unique", *unique),
            ("oneOf", one_of.is_some()),
            ("tag", tag.is_some()),
            ("of", of.is_some()),
            ("fields: {}", fields.as_ref().is_some_and(Fields::is_empty)),
            ("atMostOne", !at_most_one.is_empty()),
            ("open", *open),
            ("schema", schema.is_some()),
        ]);
        if let Some(type_ref) = type_ref {
            self.type_ref(type_ref);
        }
        if let Some(Choices(values)) = choices {
            self.add(&[
                ("enum", values.values().all(Option::is_none)),
                ("doc of a value", values.values().any(Option::is_some)),
            ]);
        }
        for (FieldName { name: _, optional }, field) in fields.iter().flatten() {
            let nullable = field.type_ref.as_ref().is_some_and(|it| it.nullable);
            self.add(&[
                ("name?: T", *optional && !nullable),
                ("name?: T | null", *optional && nullable),
                ("enum in a field", field.choices.is_some()),
            ]);
            self.definition(field);
        }
        for (Values(values), held) in when.values().flatten() {
            self.add(&[
                ("when: a, b", values.len() > 1),
                ("when: null", values.iter().any(|value| value == "null")),
                ("when: {}", held.is_empty()),
            ]);
            for held in held.values() {
                self.add(&[
                    ("when: { field: null }", matches!(held, Held::Null)),
                    ("when: { field: absent }", matches!(held, Held::Absent)),
                    ("when: { field: T }", matches!(held, Held::Type(_))),
                ]);
            }
        }
    }

    fn type_ref(&mut self, type_ref: &TypeRef) {
        let TypeRef {
            name,
            list,
            nullable,
        } = type_ref;
        self.add(&[
            ("string", name == "string"),
            ("integer", name == "integer"),
            ("number", name == "number"),
            ("boolean", name == "boolean"),
            ("object", name == "object"),
            ("any", name == "any"),
            ("uuid", name == "uuid"),
            ("timestamp", name == "timestamp"),
            ("T[]", *list && !nullable),
            ("T | null", !list && *nullable),
            ("T[] | null", *list && *nullable),
        ]);
    }

    fn operation(&mut self, operation: &Operation) {
        let Operation {
            http,
            query,
            body,
            returns,
            doc,
        } = operation;
        self.add(&[
            ("GET", http.method == Method::Get),
            ("POST", http.method == Method::Post),
            ("PUT", http.method == Method::Put),
            ("PATCH", http.method == Method::Patch),
            ("DELETE", http.method == Method::Delete),
            ("query", query.is_some()),
            ("body", body.is_some()),
            ("returns: T", returns.envelope == Envelope::Data),
            ("returns: list of T", returns.envelope == Envelope::List),
            ("returns: page of T", returns.envelope == Envelope::Page),
            ("returns: cursor of T", returns.envelope == Envelope::Cursor),
            ("doc of an operation", doc.is_some()),
        ]);
    }

    fn event(&mut self, event: &Event) {
        let Event {
            data: _,
            subject,
            doc,
            fields,
        } = event;
        self.add(&[
            ("subject", subject.is_some()),
            ("subject: null", subject.is_none()),
            ("doc of an event", doc.is_some()),
            ("event with fields", fields.is_some()),
            ("event with a type of types/", fields.is_none()),
        ]);
    }
}

#[test]
fn the_sample_has_every_part_of_the_notation() {
    let folder = Path::new(SAMPLE).join("contracts");
    let contracts = read_contracts(&folder).unwrap_or_else(|error| panic!("{error}"));

    let mut parts = Parts::default();
    for contract in contracts.values() {
        parts.contract(contract);
    }

    let missing = parts.0.into_iter().filter(|(_, written)| !written);
    let missing: Vec<_> = missing.map(|(part, _)| part).collect();
    assert!(missing.is_empty(), "the sample has no {missing:?}");
}
