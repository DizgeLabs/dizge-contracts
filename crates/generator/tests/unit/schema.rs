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
        &[json!([1]), json!([1, 1]), two],
        &[json!([]), json!([1, 2, 3])],
    );
    assert_schema(
        "A: { type: 'integer[]', unique: true }",
        &[json!([]), json!([1, 2])],
        &[json!([1, 2, 1])],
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

/// The `doc` is in the `description` of the type, so the `form` has one of its own.
#[test]
fn the_form_of_a_pattern_is_next_to_it() {
    let types =
        "A: { type: string, doc: A name., pattern: '^a$', form: one a, valid: [a], invalid: [b] }";
    let schema = contract("images", &[("types", types)]).json_schema();

    assert_eq!(
        schema["$defs"]["A"],
        json!({
            "type": "string",
            "description": "A name.",
            "allOf": [{ "pattern": "^a$", "description": "one a" }],
        })
    );
    assert_schema(types, &[json!("a")], &[json!("b")]);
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
fn a_table_knows_null_and_absent() {
    assert_schema(
        "
A:
  fields: { id?: uuid | null, after?: integer | null }
  when: { id: { uuid: {}, null: { after: absent } } }
",
        &[
            json!({ "id": null }),
            json!({ "id": "0190b0c8-1111-7000-8000-00000000000a", "after": 1 }),
            json!({ "after": 1 }),
        ],
        &[
            json!({ "id": null, "after": 1 }),
            json!({ "id": null, "after": null }),
        ],
    );
    assert_schema(
        "
A:
  fields: { id?: integer | null, order: Order | null, by: any }
  when:
    id: { 'integer, null': { by: integer } }
    order: { 'desc, null': { by: null }, asc: {} }
Order: { enum: [asc, desc] }
",
        &[
            json!({ "order": "asc", "by": "a" }),
            json!({ "order": "asc", "by": 1, "id": 1 }),
            json!({ "order": null, "by": null }),
        ],
        &[
            json!({ "order": "asc", "by": "a", "id": 1 }),
            json!({ "order": "asc", "by": "a", "id": null }),
            json!({ "order": null, "by": 1 }),
            json!({ "order": "desc", "by": 1 }),
        ],
    );
    assert_schema(
        "
Level: { enum: [low, 'null'] }
A:
  fields: { id: integer | null, level: Level, by: any }
  when:
    id: { integer: { by: integer }, null: {} }
    level: { low: {}, 'null': { by: null } }
",
        &[
            json!({ "id": null, "level": "low", "by": "a" }),
            json!({ "id": null, "level": "null", "by": null }),
            json!({ "id": 1, "level": "low", "by": 1 }),
        ],
        &[
            json!({ "id": 1, "level": "low", "by": "a" }),
            json!({ "id": null, "level": "null", "by": "a" }),
        ],
    );
}

#[test]
fn a_field_that_a_table_describes_is_there() {
    assert_schema(
        "
A:
  fields: { id: integer | null, after?: integer | null }
  when: { id: { integer: { after: integer }, null: { after: null } } }
",
        &[
            json!({ "id": 1, "after": 2 }),
            json!({ "id": null, "after": null }),
        ],
        &[json!({ "id": 1 }), json!({ "id": null })],
    );
}

#[test]
fn a_tag_is_a_field_with_one_value() {
    assert_schema(
        "A: { tag: { type: image }, fields: { id?: integer } }",
        &[
            json!({ "type": "image" }),
            json!({ "type": "image", "id": 1 }),
        ],
        &[
            json!({ "id": 1 }),
            json!({ "type": "video" }),
            json!({ "type": null }),
        ],
    );
}

const FILES: &str = "
Image: { tag: { type: image }, fields: { id: integer } }
Video: { tag: { type: video }, fields: { id: integer, sound: boolean } }
Media: { oneOf: [Image, Video] }
Text: { tag: { type: text }, fields: {} }
Link: { fields: { url: string } }
";

#[test]
fn a_union_accepts_each_of_its_types() {
    let image = json!({ "type": "image", "id": 1 });
    let video = json!({ "type": "video", "id": 1, "sound": true });
    let link = json!({ "url": "a" });
    let mixed = json!({ "type": "image", "id": 1, "sound": true });

    assert_schema(
        &format!("{FILES}A: {{ oneOf: [Media, Text] }}"),
        &[image.clone(), video.clone(), json!({ "type": "text" })],
        &[
            link.clone(),
            mixed.clone(),
            json!({ "type": "link" }),
            json!({}),
            json!([]),
            json!(null),
        ],
    );
    assert_schema(
        &format!("{FILES}A: {{ oneOf: [Media, Link] }}"),
        &[image, video, link],
        &[
            mixed,
            json!({ "type": "text" }),
            json!({ "type": "image", "url": "a" }),
            json!({}),
            json!(1),
        ],
    );
}

/// The mistakes in a record of the type `A`.
fn problems(types: &str, record: &Value) -> Vec<String> {
    let mut schema = contract("images", &[("types", types)]).json_schema();
    schema["$ref"] = json!("#/$defs/A");
    let validator = jsonschema::validator_for(&schema).expect("the schema is valid");
    let problems = validator.iter_errors(record);
    problems.map(|problem| problem.to_string()).collect()
}

#[test]
fn a_type_that_may_be_null_reports_its_own_mistakes() {
    let types = format!("{FILES}A: {{ fields: {{ media: Media | null, size: integer | null }} }}");
    let record = json!({ "media": { "type": "video", "id": 1 }, "size": "big" });

    assert_eq!(
        problems(&types, &record),
        [
            "\"sound\" is a required property",
            "\"big\" is not of type \"integer\"",
        ]
    );
}

#[test]
fn a_union_reports_only_the_type_that_was_meant() {
    let types = format!("{FILES}A: {{ oneOf: [Media, Link] }}");
    let problems = |record: Value| problems(&types, &record);

    assert_eq!(
        problems(json!({ "type": "video", "id": 1 })),
        ["\"sound\" is a required property"]
    );
    assert_eq!(
        problems(json!({ "type": "audio" })),
        ["\"audio\" is not one of \"image\" or \"video\""]
    );
    assert_eq!(problems(json!({})), ["\"url\" is a required property"]);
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
fn an_event_may_have_the_data_of_a_type() {
    let types = ("types", "ImageDto: { doc: An image., fields: {} }");
    let events = ("events", "image.resized: { data: ImageDto, subject: null }");
    let schema = |files| contract("images", files).json_schema();

    assert_eq!(schema(&[types, events]), schema(&[types]));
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

#[test]
fn a_value_of_an_enum_may_be_named_like_its_type() {
    let types = "
Mode: { enum: [Mode, Photo] }
A:
  fields: { mode: Mode | null, width?: integer }
  when: { mode: { Mode: { width: absent }, Photo: { width: integer }, null: {} } }
";
    assert_schema(
        types,
        &[
            json!({ "mode": "Mode" }),
            json!({ "mode": "Photo", "width": 5 }),
            json!({ "mode": null }),
            json!({ "mode": null, "width": 5 }),
        ],
        &[
            json!({ "mode": "Photo" }),
            json!({ "mode": "Mode", "width": 5 }),
        ],
    );
}

#[test]
fn a_part_that_the_code_chooses_may_be_anything() {
    assert_schema(
        "A: { of: T, fields: { items: 'T[]', best: T, last?: T } }",
        &[
            json!({ "items": [], "best": null }),
            json!({ "items": [1, "a", null], "best": { "id": 1 }, "last": [] }),
        ],
        &[
            json!({ "items": [] }),
            json!({ "items": null, "best": 1 }),
            json!({ "items": [], "best": 1, "next": 1 }),
        ],
    );
}
