//! The rules of `of` that `problems_of` checks.

use crate::check::{contract, problems, problems_in};
use crate::rules::{assert_fine, assert_problems, problems_of_types};

const ONLY_CODE: &str = "`Page` has an `of`, so only code can use it";

#[test]
fn a_type_may_leave_a_part_to_the_code() {
    assert_fine(&[
        "A: { of: T, fields: { a: T } }",
        "A: { of: D, fields: { a?: D, b: 'D[] | null', c: { enum: [x] } }, open: true }",
        "A: { of: T, fields: { a: T } }\nB: { of: T, fields: { b: 'T[]' } }",
        "A: { of: T, fields: { a?: T, b?: T }, atMostOne: [a, b] }",
        "A: { of: T, fields: { a: T | null, b?: string }, when: { a: { T: { b: absent }, null: {} } } }",
    ]);
}

#[test]
fn the_part_has_a_letter_of_its_own() {
    let letter = "write one capital letter in `of`, such as `T`";
    assert_problems(&[
        ("A: { of: Item, fields: { a: Item } }", letter),
        ("A: { of: t, fields: { a: t } }", letter),
        (
            "A: { of: T, fields: { a: T } }\nT: string",
            "there is a type `T` too",
        ),
        (
            "A: { of: T, fields: { a: string } }",
            "no field holds a `T`",
        ),
        (
            "A: { of: T, tag: { type: a }, fields: { a: T } }",
            "write `of` or `tag`, not both",
        ),
        ("A: { of: T, type: string }", "`of` is only for `fields`"),
    ]);
}

#[test]
fn the_letter_is_known_only_in_its_type() {
    let types = "A: { of: T, fields: { a: T } }\nB: { fields: { b: T } }";
    assert_eq!(problems_of_types(types), ["B.b: there is no type `T`"]);
}

#[test]
fn nothing_is_known_of_the_part() {
    for (field, problem) in [
        ("{ type: T, min: 1 }", "`min` is only for a number"),
        ("{ type: T, pattern: a }", "`pattern` is only for a string"),
    ] {
        let types = format!("A: {{ of: T, fields: {{ a: {field} }} }}");
        let problems = problems_of_types(&types);
        assert_eq!(problems[0], format!("A.a: {problem}"));
    }
}

#[test]
fn no_type_of_a_contract_holds_such_a_type() {
    let page = "Page: { of: T, fields: { items: 'T[]' } }";
    let types = |other: &str| format!("{page}\n{other}");
    for (other, place) in [
        ("A: { fields: { a: Page } }", "A.a"),
        ("A: { fields: { a: 'Page[] | null' } }", "A.a"),
        ("A: Page", "A"),
        (
            "A: { oneOf: [B, Page] }\nB: { tag: { type: b }, fields: {} }",
            "A",
        ),
        (
            "A: { schema: { type: array, items: { $ref: '#/$defs/Page' } } }",
            "A",
        ),
    ] {
        let expected = [format!("{place}: {ONLY_CODE}")];
        assert_eq!(problems_of_types(&types(other)), expected, "{other}");
    }

    let list = "list: { http: GET /images, returns: Page }";
    let event = "image.found: { data: Page, subject: null }";
    for (file, yaml, place) in [
        ("operations", list, "list"),
        ("events", event, "image.found"),
    ] {
        let found = problems(&[("types", page), (file, yaml)]);
        assert_eq!(found, [format!("{place}: {ONLY_CODE}")]);
    }
}

#[test]
fn another_contract_cannot_hold_it_either() {
    let page = contract("lib", &[("types", "Page: { of: T, fields: { a: T } }")]);
    let types = "A: { fields: { a: Page } }";
    let images = contract("images", &[("use", "lib: [Page]"), ("types", types)]);

    let problems = problems_in(vec![page, images]);
    assert_eq!(problems, [format!("error: images: A.a: {ONLY_CODE}")]);
}
