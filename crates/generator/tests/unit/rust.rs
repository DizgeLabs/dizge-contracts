//! The Rust package of a contract, as text.

use dizge_contracts_generator::Contracts;

use crate::check::contract;

pub const OPERATIONS: &str = "
listImages:
  http: GET /images
  query: PageParams
  returns: page of Image
  doc: >
    By name.
resizeImage: { http: 'POST /images/{imageId}/resize', query: Params, body: Size, returns: Image }
";
pub const ERRORS: &str = "
404: { IMAGE_NOT_FOUND: No such image. }
409: [IMAGE_LOCKED]
";
pub const HEADERS: &str = "
x-user-id: { type: uuid, doc: Who is asking. }
x-images-left: { type: integer }
";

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
fn a_contract_becomes_a_library() {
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
    let events = "
image.resized: { data: ResizedData, subject: imageId, doc: Not cut., fields: { imageId: uuid } }
";

    assert_eq!(
        rust_types(&[("types", types), ("events", events)]),
        r#"// Generated from contracts/big-images. Do not edit.

//! The types of the contract big-images

#![allow(clippy::all, clippy::pedantic, rustdoc::all)]

mod read;

pub use dizge_contract_types::Checked;
pub use read::schemas;

/// One image.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Image {
    #[serde(rename = "imageId")]
    pub image_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,
    /// Null for a drawing.
    #[serde(rename = "takenAt")]
    pub taken_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<Option<String>>,
}

/// Not blank.
pub type Name = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum Format {
    /// Without loss.
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
}

pub type Filter = serde_json::Value;

/// Not cut.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ResizedData {
    #[serde(rename = "imageId")]
    pub image_id: String,
}

impl ResizedData {
    /// The `type` of the event.
    pub const TYPE: &'static str = "image.resized";

    /// What the event is about.
    pub fn subject(&self) -> &str {
        &self.image_id
    }
}
"#
    );
}

#[test]
fn operations_and_errors_become_constants() {
    let code = rust_types(&[("operations", OPERATIONS), ("errors", ERRORS)]);
    let (_, modules) = code.split_once("schemas;\n").expect("the modules are last");

    assert_eq!(
        modules,
        r#"
pub mod operations {
    pub use dizge_contract_types::Operation;

    /// By name.
    ///
    /// `query: PageParams`, `returns: page of Image`
    pub const LIST_IMAGES: Operation = Operation {
        method: "GET",
        path: "/images",
    };

    /// `query: Params`, `body: Size`, `returns: Image`
    pub const RESIZE_IMAGE: Operation = Operation {
        method: "POST",
        path: "/images/{imageId}/resize",
    };
}

pub mod errors {
    pub use dizge_contract_types::ErrorCode;

    /// No such image.
    pub const IMAGE_NOT_FOUND: ErrorCode = ErrorCode {
        code: "IMAGE_NOT_FOUND",
        status: 404,
    };

    pub const IMAGE_LOCKED: ErrorCode = ErrorCode {
        code: "IMAGE_LOCKED",
        status: 409,
    };
}
"#
    );
}

#[test]
fn headers_become_constants() {
    let code = rust_types(&[("headers", HEADERS)]);
    let (_, module) = code.split_once("schemas;\n").expect("the module is last");

    assert_eq!(
        module,
        r#"
pub mod headers {
    /// Who is asking.
    ///
    /// `type: uuid`
    pub const X_USER_ID: &str = "x-user-id";

    /// `type: integer`
    pub const X_IMAGES_LEFT: &str = "x-images-left";
}
"#
    );
    assert!(!rust_types(&[]).contains("headers"));
}

#[test]
fn an_event_may_have_the_data_of_a_type() {
    let types = "Image: { fields: { id: uuid } }";
    let code = |subject| {
        let events = format!("image.added: {{ data: Image, subject: {subject} }}");
        rust_types(&[("types", types), ("events", &events)])
    };
    let without_subject = "
impl Image {
    /// The `type` of the event.
    pub const TYPE: &'static str = \"image.added\";
}
";

    assert!(code("null").ends_with(without_subject));
    assert!(code("id").contains("        &self.id\n"));
    for code in [code("null"), code("id")] {
        assert_eq!(code.matches("pub struct Image ").count(), 1, "{code}");
    }
}

#[test]
fn a_subject_may_have_the_name_of_a_rust_word() {
    let events = "image.resized: { data: ResizedData, subject: type, fields: { type: string } }";

    assert!(rust_types(&[("events", events)]).contains("        &self.type_\n"));
}

#[test]
fn a_package_has_the_version_of_its_contract() {
    let mut paint = contract("paint", &[]);
    paint.version = "2.3.4".parse().expect("the version is valid");
    let images = contract("big-images", &[("use", "paint: [Color]")]);
    let contracts = Contracts::from([("paint".to_owned(), paint)]);

    assert_eq!(
        images.rust_manifest(&contracts),
        r#"# Generated from contracts/big-images. Do not edit.

[package]
name = "dizge-contracts-big-images"
version = "1.0.0"
description = "The types of the contract big-images"
edition.workspace = true
rust-version.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
dizge-contract-types.workspace = true
dizge-contracts-paint = { path = "../paint", version = "2.3.4" }
jsonschema = { version = "0.68", default-features = false }
serde = { version = "1", features = ["derive"] }
serde_json = "1"

[lints]
workspace = true
"#
    );
}

#[test]
fn a_contract_may_stay_off_crates_io() {
    let mut images = contract("images", &[]);
    let contracts = Contracts::new();
    assert!(!images.rust_manifest(&contracts).contains("publish"));

    images.publish = false;
    let manifest = images.rust_manifest(&contracts);
    assert!(manifest.contains("repository.workspace = true\npublish = false\n\n[dep"));
}

#[test]
fn a_package_is_introduced_with_the_doc_of_its_contract() {
    let mut images = contract("images", &[]);
    images.doc = Some("Images, and their \"sizes\".\n\nIn two lines.\n".to_owned());

    let manifest = images.rust_manifest(&Contracts::new());
    let description = r#"description = "Images, and their \"sizes\".\n\nIn two lines.""#;
    assert!(manifest.contains(description), "{manifest}");

    let code = images.rust_types();
    let intro = "\n\n//! Images, and their \"sizes\".\n//!\n//! In two lines.\n\n#![allow";
    assert!(code.contains(intro), "{code}");

    let readme = images.rust_readme();
    let intro = "\n# dizge-contracts-images\n\nImages, and their \"sizes\".\n\nIn two lines.\n\n";
    assert!(readme.contains(intro), "{readme}");
    assert!(
        readme.contains("/docs/contracts/images/README.md)"),
        "{readme}"
    );
    assert!(!readme.contains('{'), "{readme}");
}

/// What a `read.rs` has after the part that is the same in every package.
fn own_part_of(code: &str) -> &str {
    let start = code.find("\nconst FILE").expect("the fixed part is first");
    &code[start..]
}

#[test]
fn a_type_with_fields_has_a_reader() {
    let types = "
Image:
  doc: One image.
  fields: { imageId: uuid, name?: string, format: { enum: [png] } }
Name: string
Order: { enum: [asc, '2'] }
Tags: { open: true, fields: { id: uuid } }
";
    let events = "image.resized: { data: ResizedData, subject: id, fields: { id: uuid } }";
    let files = [
        ("use", "paint: [Color]"),
        ("types", types),
        ("events", events),
    ];
    let code = contract("big-images", &files).rust_reader();
    let own = own_part_of(&code);

    assert_eq!(
        own,
        r#"
const FILE: &str = "big-images.json";

/// The JSON Schema of this contract and of each one it uses, by file name.
pub fn schemas() -> BTreeMap<&'static str, &'static str> {
    let mut schemas = BTreeMap::from([(FILE, include_str!("schema.json"))]);
    schemas.extend(dizge_contracts_paint::schemas());
    schemas
}

#[derive(Deserialize)]
#[serde(remote = "Image", deny_unknown_fields)]
struct Image_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "imageId")]
    pub image_id: String,
    #[serde(default, deserialize_with = "present")]
    pub name: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub format: ImageFormat,
}
checked! { Image Image_ }

text! {
    ImageFormat:
    "png" => Png,
}

text! {
    Order:
    "asc" => Asc,
    "2" => _2,
}

#[derive(Deserialize)]
#[serde(remote = "Tags")]
struct Tags_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub id: String,
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}
rest! { rest_of_Tags "id" }
checked! { Tags Tags_ }

#[derive(Deserialize)]
#[serde(remote = "ResizedData", deny_unknown_fields)]
struct ResizedData_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub id: String,
}
checked! { ResizedData ResizedData_ }
"#
    );
}

pub const FILES: &str = "
Image: { tag: { type: image }, fields: { id: uuid } }
Video: { tag: { type: video }, open: true, fields: {} }
Link: { fields: { url: string } }
Media: { doc: Seen or played., oneOf: [Image, Video] }
File: { oneOf: [Media, Link] }
";

pub fn assert_parts(code: &str, parts: &[&str]) {
    for part in parts {
        assert!(code.contains(part), "no{part}in:\n{code}");
    }
}

#[test]
fn a_union_is_an_enum_of_its_types() {
    assert_parts(
        &rust_types(&[("types", FILES)]),
        &[
            "
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(tag = \"type\", rename = \"image\")]
pub struct Image {
    pub id: String,
}
",
            "
/// Seen or played.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(untagged)]
pub enum Media {
    Image(Image),
    Video(Video),
}
",
            "
pub enum File {
    Media(Media),
    Link(Link),
}
",
        ],
    );
}

#[test]
fn a_union_is_read_by_its_tag() {
    let code = contract("big-images", &[("types", FILES)]).rust_reader();

    assert_parts(
        own_part_of(&code),
        &[
            "\ntagged! { Image Image_ \"type\" }\n",
            "\nchecked! { Link Link_ }\n",
            "
one_of! {
    Media \"type\":
    Some(\"image\") => Image,
    Some(\"video\") => Video,
}
",
            "
one_of! {
    File \"type\":
    Some(\"image\") | Some(\"video\") => Media,
    None => Link,
}
",
        ],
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
B: { enum: [self, two-words, 'a\"b', '2', 3d] }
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
    assert_line(types, r#"#[serde(rename = "2")]"#);
    assert_line(types, "_2,");
    assert_line(types, "_3d,");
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

    assert_line(types, "/// The fields that the contract does not name.");
    assert_line(
        types,
        "#[serde(flatten, serialize_with = \"read::rest_of_A\")]",
    );
    assert_line(
        types,
        "pub rest: serde_json::Map<String, serde_json::Value>,",
    );
}

#[test]
fn an_open_object_knows_which_fields_the_contract_names() {
    let types = "\
A: { open: true, fields: { imageId: uuid, note?: string } }
B: { open: true, tag: { type: b }, fields: { id: uuid } }
C: { open: true, fields: {} }
D: { of: T, open: true, fields: { data: T } }
E: { fields: { id: uuid } }";
    let code = contract("images", &[("types", types)]).rust_reader();

    assert_parts(
        &code,
        &[
            "rest! { rest_of_A \"imageId\" \"note\" }",
            "rest! { rest_of_B \"type\" \"id\" }",
            "rest! { rest_of_C }",
            "rest! { rest_of_D \"data\" }",
        ],
    );
    assert!(!code.contains("rest_of_E"));
}

#[test]
fn an_object_may_have_no_fields() {
    assert_line("A: { fields: {} }", "pub struct A {}");
}

#[test]
fn a_type_of_another_contract_is_in_its_package() {
    let uses = "text-search: [Color]\npaint: [Size]";
    let types = "A: { fields: { color: Color, sizes: 'Size[]' } }";
    let code = rust_types(&[("use", uses), ("types", types)]);

    assert!(code.contains("pub color: dizge_contracts_text_search::Color,"));
    assert!(code.contains("pub sizes: Vec<dizge_contracts_paint::Size>,"));
}

#[test]
fn an_empty_line_of_a_doc_has_no_space_at_its_end() {
    let types = r#"A: { type: string, doc: "First.\n\nSecond." }"#;

    assert!(rust_types(&[("types", types)]).contains("\n/// First.\n///\n/// Second.\n"));
}

#[test]
fn a_type_that_holds_itself_is_in_a_box() {
    assert_line(
        "Image: { fields: { from: Image | null } }",
        "pub from: Option<Box<Image>>,",
    );
    assert_line(
        "Image: { fields: { from?: Image | null } }",
        "pub from: Option<Option<Box<Image>>>,",
    );
    for types in [
        "A: { fields: { b?: B } }\nB: { fields: { a: A } }",
        "A: { fields: { b?: Other } }\nOther: B\nB: { fields: { a: A } }",
        "A: { tag: { type: a }, fields: { b?: Either } }\nEither: { oneOf: [B, C] }\n\
         B: { tag: { type: b }, fields: { a: A } }\nC: { tag: { type: c }, fields: {} }",
    ] {
        assert_line(types, "pub a: Box<A>,");
    }
}

#[test]
fn a_type_that_does_not_hold_itself_is_in_no_box() {
    let types = "Image: { fields: { sizes: 'Size[]', from: 'Image[]', all: Images, by: User } }\n\
                 Size: { fields: { image: 'Image[] | null' } }\nImages: 'Image[]'\n\
                 User: { fields: { by: User | null } }";
    for line in [
        "pub sizes: Vec<Size>,",
        "pub from: Vec<Image>,",
        "pub all: Images,",
        "pub by: User,",
        "pub image: Option<Vec<Image>>,",
    ] {
        assert_line(types, line);
    }
}

#[test]
fn a_part_that_the_code_chooses_is_a_parameter() {
    let types = "Page: { of: T, fields: { items: 'T[]', best: T | null, next?: T } }";
    let images = contract("images", &[("types", types)]);

    assert_parts(
        &images.rust_types(),
        &[
            "pub struct Page<T> {",
            "pub items: Vec<T>,",
            "pub best: Option<T>,",
            "pub next: Option<T>,",
        ],
    );
    assert_parts(
        &images.rust_reader(),
        &[
            "#[serde(bound = \"T: Deserialize<'de>\")]\nstruct Page_<T> {",
            "plain! { Page<T> Page_ \"/items\" items \"/best\" best \"/next\" next }",
        ],
    );
}

/// Serde alone reads a type when the contract has no rule for what is around the part.
#[test]
fn a_rule_around_the_part_needs_the_schema() {
    let reader = |fields: &str| {
        let types = format!(
            "A: {{ of: T, fields: {{ a: T, {fields} }}\n\
            Size: {{ fields: {{ width: {{ type: integer, min: 1 }} }} }}\n\
            Name: {{ type: string, maxLength: 9 }}\n\
            Anything: {{ schema: {{ type: array }} }}"
        );
        contract("images", &[("types", &types)]).rust_reader()
    };
    for fields in [
        "b?: 'T[] | null' }",
        "b: { type: T | null, doc: The best. } }",
        "b: string, c?: 'integer[]', d: any, e: { enum: [x] } }",
        "b: Size, c?: 'Size[] | null' }",
    ] {
        assert_parts(&reader(fields), &["plain! { A<T> A_ \"/a\" a"]);
    }
    for fields in [
        "b: { type: 'T[]', maxItems: 2 } }",
        "b: { type: 'T[]', unique: true } }",
        "b: { type: string, notBlank: true } }",
        "b: { type: integer, min: 0 } }",
        "b: uuid }",
        "b: 'Name[]' }",
        "b?: Anything }",
        "b?: T }, atMostOne: [a, b]",
        "b: string }, open: true",
    ] {
        assert_parts(&reader(fields), &["generic! { A<T> A_ \"/a\" a"]);
    }
}

/// The schema does not know the part that the code chooses. Without a schema, every object checks itself.
#[test]
fn the_fields_that_check_themselves_are_named() {
    let reader = |fields: &str| {
        let types = format!(
            "A: {{ of: T, fields: {{ {fields} }} }}\n\
            Size: {{ fields: {{ width: {{ type: integer, min: 1 }} }} }}\n\
            Color: {{ enum: [red] }}"
        );
        contract("images", &[("types", &types)]).rust_reader()
    };

    let fields = "'a/b~c': T, type?: 'Size[] | null', color: Color, count: integer";
    let expected = r#"plain! { A<T> A_ "/a~1b~0c" a_b_c "/type" type_ }"#;
    assert_parts(&reader(fields), &[expected]);
    let fields = "a: 'T[]', size: Size, count: { type: integer, min: 0 }";
    assert_parts(&reader(fields), &[r#"generic! { A<T> A_ "/a" a }"#]);
}
