//! Names that differ in the contract and are one name in the code.

use dizge_contracts_generator::Language::TypeScript;

use crate::check::{NONE, contract, problems, problems_in};

/// The fixed part of a package. Its names are taken.
const READER: &str = include_str!("../../templates/rust/read.rs");

#[test]
fn two_fields_have_two_names_in_rust() {
    let types = "Image: { fields: { imageId: uuid, image_id: uuid, name: string, type_: string, type: string } }";
    let events =
        "images.added: { data: Added, subject: null, fields: { byUser: uuid, by-user: uuid } }";

    assert_eq!(
        problems(&[("types", types), ("events", events)]),
        [
            "Image: `imageId` and `image_id` are both `image_id` in Rust",
            "Image: `type_` and `type` are both `type_` in Rust",
            "images.added: `byUser` and `by-user` are both `by_user` in Rust",
        ]
    );
}

#[test]
fn the_unknown_fields_of_an_open_type_are_in_rest() {
    let types =
        "Open: { open: true, fields: { rest: string } }\nClosed: { fields: { rest: string } }";

    assert_eq!(
        problems(&[("types", types)]),
        [
            "Open: Rust keeps the unknown fields of an open type in `rest`, so no field has this name"
        ]
    );
}

#[test]
fn two_values_have_two_names_in_rust() {
    let types = "Order: { enum: [low-light, low_light, high] }\n\
                 Image: { fields: { sort: { enum: [Name, name] } } }";

    assert_eq!(
        problems(&[("types", types)]),
        [
            "Order: `low-light` and `low_light` are both `LowLight` in Rust",
            "Image.sort: `Name` and `name` are both `Name` in Rust",
        ]
    );
}

#[test]
fn a_name_in_rust_has_a_letter_or_a_digit() {
    let types = "Rule: { fields: { _: string, sign: { enum: ['>=', '', a] } } }";

    assert_eq!(
        problems(&[("types", types)]),
        [
            "Rule: `_` has no letter or digit, so Rust cannot name it",
            "Rule.sign: `>=` has no letter or digit, so Rust cannot name it",
            "Rule.sign: `` has no letter or digit, so Rust cannot name it",
        ]
    );
}

#[test]
fn two_operations_have_two_names_in_rust() {
    let operations =
        "getImage: { http: GET /a, returns: uuid }\ngetIMAGE: { http: GET /b, returns: uuid }";

    assert_eq!(
        problems(&[("operations", operations)]),
        ["operations: `getImage` and `getIMAGE` are both `GET_IMAGE` in Rust"]
    );
}

#[test]
fn the_enum_of_a_field_is_a_type_too() {
    let types = "Image: { fields: { sort: { enum: [name] } } }\nImageSort: string";
    let events = "a.b: { data: AbSort, subject: null, fields: { id: uuid } }\n\
                  a.c: { data: Ab, subject: null, fields: { sort: { enum: [name] } } }";
    let expected = [
        "Image.sort: there is another type `ImageSort`; give this `enum` a name of its own",
        "a.c.sort: there is another type `AbSort`; give this `enum` a name of its own",
    ];

    let files = [("types", types), ("events", events)];
    assert_eq!(problems(&files), expected);
    let mut images = contract("images", &files);
    images.languages = [TypeScript].into();
    assert_eq!(
        problems_in(vec![images]),
        expected.map(|problem| format!("error: images: {problem}"))
    );
}

#[test]
fn a_type_does_not_have_a_name_that_the_package_needs() {
    let used = READER.lines().filter(|line| line.starts_with("use "));
    let used = used.flat_map(|line| line.split(|c: char| !c.is_ascii_alphanumeric()));
    let used = used.filter(|word| word.starts_with(|c: char| c.is_ascii_uppercase()));
    let own = READER
        .lines()
        .filter_map(|line| line.strip_prefix("struct "));
    let own = own.filter_map(|line| line.split(|c: char| !c.is_ascii_alphanumeric()).next());

    for name in used.chain(own).chain([
        "Box", "Checked", "Option", "Result", "Self", "String", "Vec",
    ]) {
        let expected = format!("{name}: the Rust package has a `{name}` of its own");
        assert_eq!(problems(&[("types", &format!("{name}: uuid"))]), [expected]);
    }
    assert_eq!(problems(&[("types", "Operation: uuid\nMap: uuid")]), NONE);
}

#[test]
fn names_that_only_rust_cannot_write_are_fine_without_rust() {
    let types = "Value: { open: true, fields: { imageId: uuid, image_id: uuid, rest: uuid } }\n\
                 Order: { enum: ['>=', '<='] }";
    let mut images = contract("images", &[("types", types)]);
    images.languages = [TypeScript].into();

    assert_eq!(problems_in(vec![images]), NONE);
}

#[test]
fn a_field_that_javascript_keeps_for_itself_is_refused() {
    let types = "Image: { fields: { __proto__: string } }\n\
                 Photo: { tag: { __proto__: photo }, fields: { constructor: string } }";
    assert_eq!(problems(&[("types", types)]), NONE);

    let mut images = contract("images", &[("types", types)]);
    images.languages = [TypeScript].into();
    assert_eq!(
        problems_in(vec![images]),
        ["Image", "Photo"].map(|name| {
            format!("error: images: {name}: JavaScript cannot have a field `__proto__`")
        })
    );
}
