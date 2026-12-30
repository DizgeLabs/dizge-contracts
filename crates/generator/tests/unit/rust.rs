//! The Rust types of a contract, as text. The tests of `crates/contracts` use such types.

use crate::check::contract;

fn rust_types(files: &[(&str, &str)]) -> String {
    contract("big-images", files).rust_types()
}

/// Fails unless the type has this line.
fn assert_line(types: &str, line: &str) {
    let code = rust_types(&[("types", types)]);
    let found = code.lines().any(|written| written.trim() == line);
    assert!(found, "no `{line}` in:\n{code}");
}

#[test]
fn a_contract_becomes_a_module() {
    let types = "
Image:
  doc: One image.
  fields:
    imageId: uuid
    name?: Name
    takenAt: { type: timestamp | null, doc: Null for a drawing. }
    note?: string | null
Name: { type: string, notBlank: true, doc: Not blank. }
Format:
  enum:
    png: Without loss.
    webp:
Filter: { schema: {} }
";
    let events = "image.resized: { data: ResizedData, subject: id, fields: { id: uuid } }";

    assert_eq!(contract("big-images", &[]).rust_module(), "big_images");
    assert_eq!(
        rust_types(&[("types", types), ("events", events)]),
        r#"//! Generated from contracts/big-images. Do not edit.

#![allow(clippy::all, clippy::pedantic, rustdoc::all)]

/// One image.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Image {
    #[serde(rename = "imageId")]
    pub image_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::present")]
    pub name: Option<Name>,
    /// Null for a drawing.
    #[serde(rename = "takenAt")]
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    pub taken_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "crate::present")]
    pub note: Option<Option<String>>,
}

/// Not blank.
pub type Name = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Format {
    /// Without loss.
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
}

pub type Filter = serde_json::Value;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResizedData {
    pub id: String,
}
"#
    );
}

#[test]
fn each_type_of_the_notation_has_one_in_rust() {
    for (written, rust) in [
        ("string", "String"),
        ("uuid", "String"),
        ("timestamp", "String"),
        ("integer", "i64"),
        ("number", "f64"),
        ("boolean", "bool"),
        ("object", "serde_json::Map<String, serde_json::Value>"),
        ("any", "serde_json::Value"),
        ("integer[]", "Vec<i64>"),
    ] {
        assert_line(&format!("A: '{written}'"), &format!("pub type A = {rust};"));
    }
    assert_line(
        "A: { fields: { b: 'uuid[] | null' } }",
        "pub b: Option<Vec<String>>,",
    );
}

#[test]
fn a_name_that_rust_does_not_take_is_changed() {
    let types = "
A: { fields: { type: B, self: uuid, x-image.id: uuid } }
B: { enum: [self, two-words, 'a\"b'] }
";

    assert_line(types, r#"#[serde(rename = "type")]"#);
    assert_line(types, "pub type_: B,");
    assert_line(types, "pub self_: String,");
    assert_line(types, r#"#[serde(rename = "x-image.id")]"#);
    assert_line(types, "pub x_image_id: String,");
    assert_line(types, r#"#[serde(rename = "self")]"#);
    assert_line(types, "Self_,");
    assert_line(types, r#"#[serde(rename = "two-words")]"#);
    assert_line(types, "TwoWords,");
    assert_line(types, r#"#[serde(rename = "a\"b")]"#);
}

#[test]
fn an_enum_in_a_field_is_named_after_both() {
    let types = "Image: { fields: { sortBy: { enum: [name, size] } } }";

    assert_line(types, "pub sort_by: ImageSortBy,");
    assert_line(types, "pub enum ImageSortBy {");
}

#[test]
fn an_open_object_keeps_the_fields_it_does_not_name() {
    let types = "A: { open: true, fields: { id: uuid } }";

    assert_line(types, "#[serde(flatten)]");
    assert_line(
        types,
        "pub rest: serde_json::Map<String, serde_json::Value>,",
    );
    assert!(!rust_types(&[("types", types)]).contains("deny_unknown_fields"));
}

#[test]
fn an_object_may_have_no_fields() {
    assert_line("A: { fields: {} }", "pub struct A {}");
}

#[test]
fn a_type_of_another_contract_is_in_its_module() {
    let uses = "text-search: [Color]\ntype: [Size]";
    let types = "A: { fields: { color: Color, sizes: 'Size[]' } }";
    let code = rust_types(&[("use", uses), ("types", types)]);

    assert!(code.contains("pub color: crate::text_search::Color,"));
    assert!(code.contains("pub sizes: Vec<crate::type_::Size>,"));
}

#[test]
fn an_empty_line_of_a_doc_has_no_space_at_its_end() {
    let types = r#"A: { type: string, doc: "First.\n\nSecond." }"#;

    assert!(rust_types(&[("types", types)]).contains("\n/// First.\n///\n/// Second.\n"));
}
