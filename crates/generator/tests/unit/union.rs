//! The rules of `tag` and `oneOf` that `problems_of` checks.

use crate::check::{NONE, contract, problems_in};
use crate::rules::{assert_problems, problems_of_types};

/// `Image`, `Video` and `Text` have a tag, `Link` has none.
const FILES: &str = "
Image: { tag: { type: image }, fields: { id: uuid } }
Video: { tag: { type: video }, fields: { id: uuid } }
Text: { tag: { type: text }, fields: {} }
Link: { fields: { url: string } }
Name: string
";

fn problems_of_files(types: &str) -> Vec<String> {
    problems_of_types(&format!("{FILES}{types}"))
}

#[test]
fn a_union_is_one_of_several_objects() {
    for types in [
        "A: { oneOf: [Image, Video] }",
        "A: { oneOf: [Link, Image] }",
        "A: { oneOf: [Media, Text, Link] }\nMedia: { oneOf: [Image, Video] }",
        "A: { oneOf: [Image, Note] }\nNote: { tag: { type: note }, fields: {}, open: true }",
        "A: { fields: { file: File | null, files: 'File[]' } }\nFile: { oneOf: [Image, Link] }",
    ] {
        assert_eq!(problems_of_files(types), NONE, "{types}");
    }
}

#[test]
fn a_union_names_objects_of_its_own_contract() {
    let types = format!("{FILES}A: {{ oneOf: [Image, Vdeo, Name, uuid, Color] }}");
    let images = contract("images", &[("use", "colors: [Color]"), ("types", &types)]);
    let color = "Color: { tag: { type: color }, fields: {} }";
    let colors = contract("colors", &[("types", color)]);

    assert_eq!(
        problems_in(vec![images, colors]),
        [
            "error: images: A: `Vdeo` is no type of this contract with `fields`",
            "error: images: A: `Name` is no type of this contract with `fields`",
            "error: images: A: `uuid` is no type of this contract with `fields`",
            "error: images: A: `Color` is no type of this contract with `fields`",
            "error: images: A: `oneOf` needs two or more types",
        ]
    );
}

#[test]
fn a_union_has_two_types() {
    for one in ["[]", "[Image]", "[B]", "[A]"] {
        let types = format!("A: {{ oneOf: {one} }}\nB: {{ oneOf: [A] }}");
        let problems = problems_of_files(&types);

        assert_eq!(problems[0], "A: `oneOf` needs two or more types", "{one}");
    }
}

#[test]
fn the_types_of_a_union_can_be_told_apart() {
    let apart = |first, second| {
        [format!(
            "A: `{first}` and `{second}` need a `tag` that tells them apart"
        )]
    };

    assert_eq!(
        problems_of_files(
            "A: { oneOf: [Image, Photo] }\nPhoto: { tag: { type: image }, fields: {} }"
        ),
        apart("Image", "Photo")
    );
    assert_eq!(
        problems_of_files("A: { oneOf: [Link, Image, Note] }\nNote: { fields: {} }"),
        apart("Link", "Note")
    );
    assert_eq!(
        problems_of_files("A: { oneOf: [Image, Media] }\nMedia: { oneOf: [Image, Video] }"),
        apart("Image", "Image")
    );
}

#[test]
fn a_union_that_holds_itself_is_refused() {
    let problems = problems_of_files("A: { oneOf: [B, Image] }\nB: { oneOf: [A, Video] }");

    assert_eq!(problems.len(), 2, "{problems:?}");
}

#[test]
fn the_tag_is_the_same_field_in_each_type() {
    assert_eq!(
        problems_of_files("A: { oneOf: [Image, Note] }\nNote: { tag: { kind: note }, fields: {} }"),
        ["A: the `tag` of each type needs the same field"]
    );
}

#[test]
fn a_type_without_a_tag_does_not_look_like_one_with_it() {
    for note in [
        "{ fields: { type?: string } }",
        "{ fields: {}, open: true }",
    ] {
        assert_eq!(
            problems_of_files(&format!("A: {{ oneOf: [Image, Note] }}\nNote: {note}")),
            ["A: `Note` needs a `tag`"],
            "{note}"
        );
    }
}

#[test]
fn a_tag_is_not_written_as_a_field_too() {
    assert_problems(&[(
        "A: { tag: { type: a }, fields: { type?: string } }",
        "`type` is in `tag`, so it is no field too",
    )]);
}

#[test]
fn a_rule_may_name_one_of_the_types_of_a_union() {
    let types = |held| {
        format!(
            "File: {{ oneOf: [Media, Text, Link] }}\nMedia: {{ oneOf: [Image, Video] }}\n\
             A:\n  fields: {{ id: uuid | null, file: File, media: Media }}\n  \
               when: {{ id: {{ uuid: {{}}, null: {held} }} }}"
        )
    };

    for held in [
        "{ file: Link }",
        "{ file: Image, media: Video }",
        "{ file: Media }",
    ] {
        assert_eq!(problems_of_files(&types(held)), NONE, "{held}");
    }
    assert_eq!(
        problems_of_files(&types("{ file: 'Link[]', media: File }")),
        [
            "A.when.id: `file` does not hold `Link[]`",
            "A.when.id: `media` does not hold `File`",
        ]
    );
}
