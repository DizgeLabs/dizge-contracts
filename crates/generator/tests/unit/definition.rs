//! What a types file says, and the mistakes it is refused for.

use dizge_contracts_generator::{Definitions, definitions_of};

const PAGE_PARAMS: &str = "
PageParams:
  doc: Which page of a list.
  fields:
    size?: { type: integer, min: 1, max: 100, doc: Absent means 20. }
    after: { type: uuid }
";

fn read(yaml: &str) -> Definitions {
    definitions_of("page.yaml", yaml).expect("the file is valid")
}

fn refusal_of(yaml: &str) -> String {
    definitions_of("page.yaml", yaml)
        .expect_err("the file is not valid")
        .to_string()
}

#[test]
fn a_type_has_its_doc_and_its_fields() {
    let definitions = read(PAGE_PARAMS);
    let page_params = &definitions["PageParams"];
    let (_, size) = page_params.fields.first().expect("size is a field");

    assert_eq!(page_params.doc.as_deref(), Some("Which page of a list."));
    assert_eq!(size.type_name, "integer");
    assert_eq!((size.min, size.max), (Some(1), Some(100)));
    assert_eq!(size.doc.as_deref(), Some("Absent means 20."));
}

#[test]
fn a_question_mark_makes_a_field_optional() {
    let definitions = read(PAGE_PARAMS);
    let names: Vec<_> = definitions["PageParams"]
        .fields
        .keys()
        .map(|field| (field.name.as_str(), field.optional))
        .collect();

    assert_eq!(names, [("size", true), ("after", false)]);
}

#[test]
fn a_field_name_is_shown_as_it_is_written() {
    let definitions = read(PAGE_PARAMS);
    let names: Vec<_> = definitions["PageParams"]
        .fields
        .keys()
        .map(ToString::to_string)
        .collect();

    assert_eq!(names, ["size?", "after"]);
}

#[test]
fn types_keep_the_order_of_the_file() {
    let definitions = read("B: { fields: {} }\nC: { fields: {} }\nA: { fields: {} }\n");

    assert!(definitions.keys().eq(["B", "C", "A"]));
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
fn a_name_written_twice_is_refused() {
    let field = refusal_of("P:\n  fields:\n    a: { type: uuid }\n    a: { type: string }\n");
    let definition = refusal_of("P: { fields: {} }\nP: { fields: {} }\n");

    assert!(field.contains("duplicate mapping key: a"), "{field}");
    assert!(
        definition.contains("duplicate mapping key: P"),
        "{definition}"
    );
}

#[test]
fn a_field_without_a_type_is_refused() {
    let refusal = refusal_of("P:\n  fields:\n    size: { min: 1 }\n");

    assert!(refusal.contains("missing field `type`"), "{refusal}");
}
