//! What the JSON Schema of a type accepts and refuses.

use serde_json::{Value, json};

use crate::check::contract;

/// Tries values on the type `A`.
fn assert_schema(types: &str, accepted: &[Value], refused: &[Value]) {
    let mut schema = contract("images", &[("types", types)]).json_schema();
    schema["$ref"] = json!("#/$defs/A");
    let validator = jsonschema::validator_for(&schema).expect("the schema is valid");

    for value in accepted {
        assert!(validator.is_valid(value), "{types} refuses {value}");
    }
    for value in refused {
        assert!(!validator.is_valid(value), "{types} accepts {value}");
    }
}

#[test]
fn a_type_of_the_notation_is_one_of_json() {
    let texts = [json!("a"), json!("")];
    let numbers = [json!(1), json!(1.5)];

    assert_schema("A: string", &texts, &[json!(1), json!(null)]);
    assert_schema("A: number", &numbers, &[json!("1"), json!(null)]);
    assert_schema(
        "A: integer",
        &[json!(1), json!(-1)],
        &[json!(1.5), json!("1")],
    );
    assert_schema("A: boolean", &[json!(true)], &[json!("true"), json!(0)]);
    assert_schema(
        "A: object",
        &[json!({}), json!({ "a": 1 })],
        &[json!([]), json!(null)],
    );
    assert_schema("A: any", &[json!(null), json!([1]), json!({})], &[]);
}

#[test]
fn a_uuid_has_hyphens() {
    assert_schema(
        "A: uuid",
        &[
            json!("0190b0c8-1111-7000-8000-00000000000a"),
            json!("0190B0C8-1111-7000-8000-00000000000A"),
        ],
        &[
            json!("0190b0c8111170008000000000000000"),
            json!("0190b0c8-1111-7000-8000-00000000000g"),
            json!("0190b0c8-1111-7000-8000-00000000000a "),
        ],
    );
}

#[test]
fn a_timestamp_has_a_time_zone_and_at_most_microseconds() {
    assert_schema(
        "A: timestamp",
        &[
            json!("2026-12-31T23:59:59Z"),
            json!("2026-12-31T23:59:59.123456+03:00"),
        ],
        &[
            json!("2026-12-31T23:59:59"),
            json!("2026-12-31T23:59:59.1234567Z"),
            json!("2026-13-31T23:59:59Z"),
            json!("2026-12-31T24:00:00Z"),
            json!("2026-12-31 23:59:59Z"),
            json!("2026-12-31"),
        ],
    );
}

#[test]
fn a_field_may_hold_a_list_or_null() {
    assert_schema(
        "A: { fields: { tags: 'string[] | null' } }",
        &[
            json!({ "tags": [] }),
            json!({ "tags": ["a"] }),
            json!({ "tags": null }),
        ],
        &[
            json!({ "tags": "a" }),
            json!({ "tags": [1] }),
            json!({ "tags": [null] }),
        ],
    );
}

#[test]
fn a_type_has_limits() {
    let two = json!([1, 2]);

    assert_schema(
        "A: { type: integer, min: 1, max: 3 }",
        &[json!(1), json!(3)],
        &[json!(0), json!(4)],
    );
    assert_schema(
        "A: { type: string, minLength: 2, maxLength: 3 }",
        &[json!("ab"), json!("abc")],
        &[json!("a"), json!("abcd")],
    );
    assert_schema(
        "A: { type: 'integer[]', minItems: 1, maxItems: 2 }",
        &[json!([1]), two],
        &[json!([]), json!([1, 2, 3])],
    );
}

#[test]
fn a_limit_leaves_null_alone() {
    assert_schema(
        "A: { fields: { size: { type: integer | null, min: 1 } } }",
        &[json!({ "size": null }), json!({ "size": 1 })],
        &[json!({ "size": 0 })],
    );
}

#[test]
fn a_text_has_a_pattern_and_is_not_blank() {
    assert_schema(
        "A: { type: string, pattern: '^[a-z ]*$', valid: [a], invalid: [A], notBlank: true }",
        &[json!("a"), json!(" a ")],
        &[json!("A"), json!(""), json!("  ")],
    );
    assert_schema(
        "A: { type: string, notBlank: true }",
        &[json!("ı"), json!("\u{feff}")],
        &[json!("\t\n"), json!("\u{a0}\u{2003}\u{85}")],
    );
}

#[test]
fn a_named_type_keeps_its_rules_where_it_is_used() {
    assert_schema(
        "Name: { type: string, notBlank: true }\nA: { type: Name, maxLength: 3 }",
        &[json!("abc")],
        &[json!("abcd"), json!(" ")],
    );
}

#[test]
fn an_enum_has_only_its_values() {
    assert_schema(
        "A: { enum: { png: Without loss., webp: } }",
        &[json!("png"), json!("webp")],
        &[json!("gif"), json!(null)],
    );
}

#[test]
fn an_object_has_the_fields_that_are_listed() {
    let fields = "fields: { id: integer, tag?: string }";

    assert_schema(
        &format!("A: {{ {fields} }}"),
        &[json!({ "id": 1 }), json!({ "id": 1, "tag": "a" })],
        &[
            json!({}),
            json!({ "id": 1, "tag": null }),
            json!({ "id": 1, "tga": "a" }),
            json!([]),
        ],
    );
    assert_schema(
        &format!("A: {{ {fields}, open: true }}"),
        &[json!({ "id": 1, "other": null })],
        &[json!({ "other": null })],
    );
}

#[test]
fn a_table_decides_what_the_other_fields_hold() {
    assert_schema(
        "
Name: { type: string, notBlank: true }
A:
  fields:
    status?: { enum: [queued, running, failed, done] }
    error: string | null
  when:
    status:
      queued, running: { error: null }
      failed: { error: Name }
      done: {}
",
        &[
            json!({ "status": "queued", "error": null }),
            json!({ "status": "failed", "error": "Full." }),
            json!({ "status": "done", "error": null }),
            json!({ "status": "done", "error": "" }),
            json!({ "error": "" }),
        ],
        &[
            json!({ "status": "queued", "error": "Full." }),
            json!({ "status": "running", "error": "Full." }),
            json!({ "status": "failed", "error": null }),
            json!({ "status": "failed", "error": " " }),
        ],
    );
}

#[test]
fn at_most_one_field_has_a_value() {
    assert_schema(
        "A: { fields: { a?: any, b?: any, c?: any }, atMostOne: [a, b, c] }",
        &[
            json!({}),
            json!({ "a": 1 }),
            json!({ "c": 1 }),
            json!({ "a": 1, "b": null, "c": null }),
        ],
        &[
            json!({ "a": 1, "b": 1 }),
            json!({ "a": 1, "c": 1 }),
            json!({ "b": 1, "c": 1 }),
        ],
    );
}

#[test]
fn a_json_schema_is_used_as_it_is() {
    assert_schema(
        "A: { doc: Even., schema: { type: integer, multipleOf: 2 } }",
        &[json!(2)],
        &[json!(1)],
    );
    assert_schema("A: { doc: Nothing., schema: false }", &[], &[json!(1)]);
}

#[test]
fn a_doc_is_the_description() {
    let types = "A: { doc: An image., fields: { id: { type: uuid, doc: Never changes. } } }";
    let schema = contract("images", &[("types", types)]).json_schema();

    assert_eq!(schema["$defs"]["A"]["description"], "An image.");
    assert_eq!(
        schema["$defs"]["A"]["properties"]["id"]["description"],
        "Never changes."
    );
}

#[test]
fn the_data_of_an_event_is_a_type() {
    let events = "image.resized: { data: ResizedData, subject: id, fields: { id: integer } }";
    let mut schema = contract("images", &[("events", events)]).json_schema();
    schema["$ref"] = json!("#/$defs/ResizedData");

    assert!(jsonschema::is_valid(&schema, &json!({ "id": 1 })));
    assert!(!jsonschema::is_valid(&schema, &json!({ "id": 1, "by": 2 })));
}

#[test]
fn a_type_of_another_contract_is_in_its_own_file() {
    let types = "A: { fields: { color: Color, size: Size, disk: Disk } }\nColor: string";
    let uses = "colors: [Shade]\ndisks: [Size, Disk]";
    let schema = contract("images", &[("use", uses), ("types", types)]).json_schema();
    let fields = &schema["$defs"]["A"]["properties"];

    assert_eq!(fields["color"], json!({ "$ref": "#/$defs/Color" }));
    assert_eq!(fields["size"], json!({ "$ref": "disks.json#/$defs/Size" }));
    assert_eq!(fields["disk"], json!({ "$ref": "disks.json#/$defs/Disk" }));
}
