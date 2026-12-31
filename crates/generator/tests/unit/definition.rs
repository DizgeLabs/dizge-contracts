//! What a types file says, and the mistakes it is refused for.

use dizge_contracts_generator::{
    Choices, Definition, Definitions, Held, Tag, TypeRef, Values, from_yaml,
};
use serde_json::json;

/// The only type of a file.
fn read(yaml: &str) -> Definition {
    let mut definitions: Definitions = from_yaml("page.yaml", yaml).expect("the file is valid");
    let (_, definition) = definitions.pop().expect("the file has a type");
    definition
}

fn refusal_of(yaml: &str) -> String {
    from_yaml::<Definitions>("page.yaml", yaml)
        .expect_err("the file is not valid")
        .to_string()
}

fn type_ref(written: &str) -> TypeRef {
    written.to_owned().try_into().expect("this is a type")
}

fn choices<const N: usize>(values: [(&str, Option<&str>); N]) -> Choices {
    let owned = values.map(|(value, doc)| (value.to_owned(), doc.map(str::to_owned)));
    Choices(owned.into())
}

#[test]
fn types_keep_the_order_of_the_file() {
    let definitions: Definitions =
        from_yaml("page.yaml", "B: uuid\nC: uuid\nA: uuid\n").expect("the file is valid");

    assert!(definitions.keys().eq(["B", "C", "A"]));
}

#[test]
fn a_question_mark_makes_a_field_optional() {
    let page = read("P:\n  fields:\n    size?: integer\n    after: uuid\n");
    let fields = page.fields.expect("P has fields");
    let names: Vec<_> = fields
        .keys()
        .map(|field| (field.name.as_str(), field.optional, field.to_string()))
        .collect();

    assert_eq!(
        names,
        [
            ("size", true, "size?".to_owned()),
            ("after", false, "after".to_owned())
        ]
    );
}

#[test]
fn a_field_is_written_short_or_long() {
    let page =
        read("P:\n  fields:\n    a: uuid | null\n    b: { type: uuid | null, doc: Last. }\n");
    let fields: Vec<_> = page.fields.iter().flatten().collect();
    let [(_, short), (_, long)] = fields[..] else {
        panic!("P has two fields")
    };

    assert_eq!(short.type_ref, Some(type_ref("uuid | null")));
    assert_eq!(short.doc, None);
    assert_eq!(long.type_ref, Some(type_ref("uuid | null")));
    assert_eq!(long.doc.as_deref(), Some("Last."));
}

#[test]
fn the_rules_of_a_text_are_read() {
    let name = read(
        "
Name:
  type: string
  pattern: '^[a-z]+$'
  valid: [disk, 'no']
  invalid: [Disk, 1.10]
  notBlank: true
  minLength: 1
  maxLength: 20
",
    );

    assert_eq!(name.type_ref, Some(type_ref("string")));
    assert_eq!(name.pattern.as_deref(), Some("^[a-z]+$"));
    assert_eq!(name.valid, ["disk", "no"]);
    assert_eq!(name.invalid, ["Disk", "1.10"]);
    assert!(name.not_blank);
    assert_eq!((name.min_length, name.max_length), (Some(1), Some(20)));
}

#[test]
fn the_limits_of_a_number_and_a_list_are_read() {
    let size = read("Size: { type: integer, min: -1, max: 100 }");
    let tags = read("Tags: { type: 'string[]', minItems: 1, maxItems: 5, unique: true }");

    assert_eq!((size.min, size.max), (Some(-1), Some(100)));
    assert_eq!((tags.min_items, tags.max_items), (Some(1), Some(5)));
    assert_eq!((tags.unique, size.unique), (true, false));
}

#[test]
fn an_enum_is_a_list_or_a_map_with_docs() {
    let list = read("Order: { enum: [desc, asc] }");
    let map = read("Order:\n  enum:\n    desc: Largest first.\n    asc:\n");

    assert_eq!(list.choices, Some(choices([("desc", None), ("asc", None)])));
    assert_eq!(
        map.choices,
        Some(choices([("desc", Some("Largest first.")), ("asc", None)]))
    );
}

#[test]
fn when_says_what_the_other_fields_hold() {
    let image = read(
        "
Image:
  when:
    status:
      queued, running: { resizedAt: null }
      done: { resizedAt: timestamp }
      null: { resizedAt: absent }
",
    );
    let rules = &image.when["status"];
    let held = |values: &[&str]| {
        let values = values.iter().map(|value| (*value).to_owned()).collect();
        &rules[&Values(values)]["resizedAt"]
    };

    assert_eq!(*held(&["queued", "running"]), Held::Null);
    assert_eq!(*held(&["done"]), Held::Type(type_ref("timestamp")));
    assert_eq!(*held(&["null"]), Held::Absent);
}

#[test]
fn a_tag_is_one_field_and_its_value() {
    let image = read("Image: { tag: { type: image }, fields: {} }");
    let tag = Tag {
        field: "type".to_owned(),
        value: "image".to_owned(),
    };

    assert_eq!(image.tag, Some(tag));
    for wrong in ["{}", "{ type: image, kind: image }"] {
        let refusal = refusal_of(&format!("Image:\n  tag: {wrong}\n  fields: {{}}\n"));

        assert!(
            refusal.contains("`tag` is one field and its value"),
            "{refusal}"
        );
        assert!(refusal.contains("page.yaml:2:8"), "{refusal}");
    }
}

#[test]
fn a_union_names_its_types() {
    let file = read("File: { oneOf: [Image, Video] }");
    let image = read("Image: { fields: {} }");

    assert_eq!(
        file.one_of,
        Some(vec!["Image".to_owned(), "Video".to_owned()])
    );
    assert_eq!(image.one_of, None);
}

#[test]
fn an_object_may_be_open_and_allow_one_field_of_several() {
    let page = read("Page: { fields: {}, atMostOne: [cursor, offset], open: true }");
    let closed = read("Page: { fields: {} }");

    assert_eq!(page.at_most_one, ["cursor", "offset"]);
    assert!(page.open);
    assert!(!closed.open);
}

#[test]
fn a_json_schema_is_kept_as_it_is_written() {
    let value = read("Value: { schema: { type: [string, 'null'], maxLength: 5 } }");
    let schema = value.schema.expect("the type has a schema");

    assert_eq!(
        schema,
        json!({ "type": ["string", "null"], "maxLength": 5 })
    );
    assert_eq!(
        schema.to_string(),
        r#"{"type":["string","null"],"maxLength":5}"#
    );
}

#[test]
fn a_misspelled_key_is_refused_with_its_place() {
    let in_a_field = refusal_of("P:\n  fields:\n    size?: { type: integer, mim: 1 }\n");
    let in_a_type = refusal_of("P:\n  feilds: {}\n");

    assert!(in_a_field.contains("unknown field `mim`"), "{in_a_field}");
    assert!(in_a_field.contains("page.yaml:3:29"), "{in_a_field}");
    assert!(in_a_type.contains("unknown field `feilds`"), "{in_a_type}");
    assert!(in_a_type.contains("page.yaml:2:3"), "{in_a_type}");
}

#[test]
fn a_misspelled_type_is_refused_with_its_place() {
    let short = refusal_of("P:\n  fields:\n    a: uuid|null\n");
    let long = refusal_of("P:\n  fields:\n    a: { type: uuid|null }\n");

    assert!(short.contains("`uuid|null` is not a type"), "{short}");
    assert!(short.contains("page.yaml:3:8"), "{short}");
    assert!(long.contains("page.yaml:3:16"), "{long}");
}

#[test]
fn a_field_without_a_text_or_a_map_is_refused() {
    for field in ["a:", "a: null", "a: [uuid]", "a: 1"] {
        let refusal = refusal_of(&format!("P:\n  fields:\n    {field}\n"));

        assert!(refusal.contains("expected the name of a type"), "{refusal}");
    }
}

#[test]
fn a_name_written_twice_is_refused() {
    let field = refusal_of("P:\n  fields:\n    a: uuid\n    a: string\n");
    let definition = refusal_of("P: uuid\nP: string\n");
    let value = refusal_of("P: { enum: [a, b, a] }\n");

    assert!(field.contains("duplicate mapping key: a"), "{field}");
    assert!(
        definition.contains("duplicate mapping key: P"),
        "{definition}"
    );
    assert!(value.contains("`a` is written twice"), "{value}");
}
