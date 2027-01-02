//! The rules of one type, and between its fields, that `problems_of` checks.

use crate::check::{NONE, contract, problems, problems_in};

pub fn problems_of_types(yaml: &str) -> Vec<String> {
    problems(&[("types", yaml)])
}

/// Each pair is one type `A` and its only problem.
pub fn assert_problems(pairs: &[(&str, &str)]) {
    for (yaml, problem) in pairs {
        assert_eq!(problems_of_types(yaml), [format!("A: {problem}")], "{yaml}");
    }
}

pub fn assert_fine(types: &[&str]) {
    for yaml in types {
        assert_eq!(problems_of_types(yaml), NONE, "{yaml}");
    }
}

#[test]
fn a_type_says_once_what_it_is() {
    let problem = "write one of `type`, `enum`, `fields`, `oneOf` and `schema`";

    assert_fine(&[
        "A: string",
        "A: { enum: [a] }",
        "A: { fields: {} }",
        "A: { schema: {} }",
    ]);
    assert_problems(&[
        ("A: { doc: Nothing. }", problem),
        ("A: { type: string, enum: [a] }", problem),
        ("A: { type: object, fields: {} }", problem),
        ("A: { fields: {}, schema: {} }", problem),
        ("A: { fields: {}, oneOf: [A, A] }", problem),
    ]);
}

#[test]
fn a_field_without_a_type_is_found_once() {
    assert_eq!(
        problems_of_types("Page: { fields: { size: { min: 1 } } }"),
        ["Page.size: write one of `type`, `enum`, `fields`, `oneOf` and `schema`"]
    );
}

#[test]
fn a_field_with_fields_or_a_schema_needs_a_type_with_a_name() {
    let types = "A: { fields: { b: { fields: {} }, c: { schema: {} }, d: { enum: [x] }, e: { oneOf: [] } } }";

    assert_eq!(
        problems_of_types(types),
        [
            "A.b: write `fields`, `oneOf` and `schema` in a type with a name",
            "A.c: write `fields`, `oneOf` and `schema` in a type with a name",
            "A.e: write `fields`, `oneOf` and `schema` in a type with a name",
            "A.e: `oneOf` needs two or more types",
        ]
    );
}

#[test]
fn a_type_with_a_name_is_never_null() {
    assert_problems(&[(
        "A: string | null",
        "write `| null` where the type is used, not here",
    )]);
}

#[test]
fn an_enum_has_values() {
    assert_problems(&[("A: { enum: [] }", "`enum` has no values")]);
}

#[test]
fn a_type_leads_to_one_that_says_what_it_is() {
    assert_eq!(
        problems_of_types("A: B\nB: C\nC: A\nD: string"),
        [
            "A: `B` leads nowhere",
            "B: `C` leads nowhere",
            "C: `A` leads nowhere",
        ]
    );
}

#[test]
fn a_key_is_only_for_its_kind_of_type() {
    assert_fine(&[
        "A: { type: string, notBlank: true, minLength: 1, maxLength: 2 }",
        "A: { type: integer, min: 1, max: 2 }",
        "A: { type: number, min: 1, max: 1 }",
        "A: { type: 'uuid[]', minItems: 1, maxItems: 2, unique: true }",
        "A: { fields: { a?: uuid, b?: uuid }, atMostOne: [a, b], open: true, tag: { type: a } }",
    ]);
    assert_problems(&[
        (
            "A: { type: uuid, notBlank: true }",
            "`notBlank` is only for a string",
        ),
        (
            "A: { type: integer, minLength: 1 }",
            "`minLength` is only for a string",
        ),
        (
            "A: { type: 'string[]', maxLength: 1 }",
            "`maxLength` is only for a string",
        ),
        ("A: { type: string, min: 1 }", "`min` is only for a number"),
        (
            "A: { type: 'integer[]', max: 1 }",
            "`max` is only for a number",
        ),
        (
            "A: { type: string, minItems: 1 }",
            "`minItems` is only for a list",
        ),
        (
            "A: { enum: [a], maxItems: 1 }",
            "`maxItems` is only for a list",
        ),
        (
            "A: { type: string, unique: true }",
            "`unique` is only for a list",
        ),
        (
            "A: { type: object, tag: { type: a } }",
            "`tag` is only for `fields`",
        ),
        (
            "A: { type: object, when: { a: {} } }",
            "`when` is only for `fields`",
        ),
        (
            "A: { type: object, atMostOne: [a, b] }",
            "`atMostOne` is only for `fields`",
        ),
        (
            "A: { schema: {}, open: true }",
            "`open` is only for `fields`",
        ),
    ]);
    assert_eq!(
        problems_of_types("A: { type: uuid, pattern: a, valid: [a], invalid: [b] }"),
        ["A: `pattern` is only for a string"]
    );
}

#[test]
fn a_key_looks_through_the_names_of_types() {
    let types = "Name: Text\nText: string\nTags: 'Name[]'\n\
                 A: { fields: { name: { type: Name, maxLength: 5 }, tags: { type: Tags, maxItems: 5 } } }\n\
                 B: { fields: { name: { type: Name, max: 5 }, tags: { type: Tags, maxLength: 5 } } }";

    assert_eq!(
        problems_of_types(types),
        [
            "B.name: `max` is only for a number",
            "B.tags: `maxLength` is only for a string",
        ]
    );
}

#[test]
fn the_keys_of_a_type_that_does_not_exist_are_not_judged() {
    assert_problems(&[("A: { type: Nmae, maxLength: 5 }", "there is no type `Nmae`")]);
}

#[test]
fn a_name_is_followed_into_the_contract_that_writes_it() {
    let images = contract(
        "images",
        &[
            ("use", "colors: [Color]\ndisks: [Size]"),
            ("types", "Unit: string\nA: { type: Size, min: 1 }"),
        ],
    );
    let colors = contract("colors", &[("types", "Color: string\nSize: string")]);
    let disks = contract("disks", &[("types", "Size: Unit\nUnit: integer")]);

    assert_eq!(problems_in(vec![images, colors, disks]), NONE);
}

#[test]
fn a_lower_limit_is_not_above_the_upper_one() {
    assert_problems(&[
        (
            "A: { type: integer, min: 2, max: 1 }",
            "`min` is larger than `max`",
        ),
        (
            "A: { type: string, minLength: 2, maxLength: 1 }",
            "`minLength` is larger than `maxLength`",
        ),
        (
            "A: { type: 'uuid[]', minItems: 2, maxItems: 1 }",
            "`minItems` is larger than `maxItems`",
        ),
    ]);
}

#[test]
fn the_examples_of_a_pattern_are_tried() {
    let types =
        "A: { type: string, pattern: '^[a-z]+$', valid: [disk, Disk], invalid: [disk1, disks] }";

    assert_eq!(
        problems_of_types(types),
        [
            "A: `pattern` refuses `Disk` of `valid`",
            "A: `pattern` accepts `disks` of `invalid`",
        ]
    );
}

#[test]
fn a_pattern_has_examples_and_examples_have_a_pattern() {
    let alone = "`valid` and `invalid` are examples of a `pattern`";

    assert_problems(&[
        (
            "A: { type: string, pattern: a, valid: [a] }",
            "`pattern` needs an example in `invalid`",
        ),
        (
            "A: { type: string, pattern: a, invalid: [b] }",
            "`pattern` needs an example in `valid`",
        ),
        ("A: { type: string, valid: [a] }", alone),
        ("A: { type: string, invalid: [a] }", alone),
    ]);
}

#[test]
fn the_form_of_a_pattern_is_one_line() {
    let of = |form: &str| {
        let rest = "pattern: a, valid: [a], invalid: [b]";
        problems_of_types(&format!("A: {{ type: string, {rest}, form: {form} }}"))
    };

    assert_eq!(of("the letter a"), NONE);
    assert_eq!(of("\"the letter a\\n\""), NONE);
    for form in ["''", "' '", "\"the letter\\na\""] {
        assert_eq!(of(form), ["A: `form` is one line of text"], "{form}");
    }
    assert_eq!(
        problems_of_types("A: { type: string, form: the letter a }"),
        ["A: `form` says in words what a `pattern` asks for"]
    );
}

#[test]
fn a_pattern_that_is_not_readable_is_refused() {
    assert_problems(&[(
        "A: { type: string, pattern: '^(a$', valid: [a], invalid: [b] }",
        "`pattern` is not readable: error: unclosed group",
    )]);
}

#[test]
fn a_pattern_means_the_same_in_every_language() {
    for short in ["d", "D", "w", "W", "s", "S", "b", "B"] {
        let pattern = format!(r"^(a|\{short})$");
        let types =
            format!("A: {{ type: string, pattern: '{pattern}', valid: [a], invalid: [bc] }}");

        assert_eq!(
            problems_of_types(&types),
            [r"A: languages differ on `\d`; write `[0-9]`, and so on"],
            "{pattern}"
        );
    }
}

#[test]
fn a_ref_in_a_schema_names_a_type() {
    let schema = r##"A:
  schema:
    items: { $ref: "#/$defs/A" }
    anyOf: [{ $ref: "#/$defs/B" }, { $ref: "#/$defs/string" }, { $ref: A }]
    properties: { $ref: { type: string }, $dynamicRef: { type: string } }
"##;

    assert_eq!(
        problems_of_types(schema),
        [
            "A: `$ref: #/$defs/B` leads to no type",
            "A: `$ref: #/$defs/string` leads to no type",
            "A: `$ref: A` leads to no type",
        ]
    );
}

#[test]
fn a_ref_in_a_schema_stays_in_its_contract() {
    let types = r##"A: { schema: { $ref: "#/$defs/Size" } }"##;
    let images = contract("images", &[("use", "disks: [Size]"), ("types", types)]);
    let disks = contract("disks", &[("types", "Size: integer")]);

    assert_eq!(
        problems_in(vec![images, disks]),
        ["error: images: A: `$ref: #/$defs/Size` leads to no type"]
    );
}

#[test]
fn a_query_has_fields() {
    let types = "Page: { fields: {} }\nFirst: Page\nOrder: { enum: [asc] }\nPages: 'Page[]'";
    let problems_of_query = |query| {
        let operation = format!("getImage: {{ http: GET /images, query: {query}, returns: uuid }}");
        problems(&[("types", types), ("operations", &operation)])
    };

    for query in ["Page", "First"] {
        assert_eq!(problems_of_query(query), NONE, "{query}");
    }
    for query in ["Order", "Pages", "uuid"] {
        let problem = "getImage: `query` needs a type with `fields`";
        assert_eq!(problems_of_query(query), [problem], "{query}");
    }
}

/// `rules` is the table of `status`, which is `queued`, `failed` or `done`.
fn problems_of_when(rules: &str) -> Vec<String> {
    problems_of_types(&format!(
        "Status: {{ enum: [queued, failed, done] }}\n\
         Name: string\n\
         Text: {{ type: string, notBlank: true }}\n\
         A:\n  fields: {{ id: uuid, status: Status, kind: {{ enum: [a] }}, error?: Name | null, extra?: any }}\n  \
           when: {{ status: {rules} }}"
    ))
}

#[test]
fn a_table_has_a_rule_for_each_value() {
    assert_eq!(
        problems_of_when("{ 'queued, failed': { error: null }, done: {} }"),
        NONE
    );
    assert_eq!(
        problems_of_when("{ 'queued, failled': {}, queued: {} }"),
        [
            "A.when.status: there is no value `failled`",
            "A.when.status: `queued` is written twice",
            "A.when.status: `failed` is missing; without a rule it is `failed: {}`",
            "A.when.status: `done` is missing; without a rule it is `done: {}`",
        ]
    );
}

#[test]
fn a_rule_only_narrows_what_a_field_holds() {
    assert_eq!(
        problems_of_when(
            "{ queued: { error: Text, extra: uuid }, failed: { error: Name | null }, done: { id: uuid } }"
        ),
        NONE
    );
    assert_eq!(
        problems_of_when(
            "{ queued: { id: null, eror: null }, failed: { id: uuid | null, error: uuid }, done: { error: 'Text[]', kind: Status } }"
        ),
        [
            "A.when.status: `id` is never null",
            "A.when.status: there is no field `eror`",
            "A.when.status: `id` is never null",
            "A.when.status: `error` does not hold `uuid`",
            "A.when.status: `error` does not hold `Text[]`",
            "A.when.status: `kind` does not hold `Status`",
        ]
    );
    assert_eq!(
        problems_of_when("{ queued: { error: Txet }, failed: {}, done: {} }"),
        ["A.when.status: there is no type `Txet`"]
    );
}

#[test]
fn a_table_is_for_a_field_with_an_enum() {
    let fields = "fields: { one: { enum: [a] }, all: 'Status[]', id: uuid }";
    let when = "when: { on: { a: {} }, all: { a: {} }, id: { a: {} }, one: { b: {}, a: {} } }";

    assert_eq!(
        problems_of_types(&format!(
            "Status: {{ enum: [a] }}\nA: {{ {fields}, {when} }}"
        )),
        [
            "A.when.on: no field of this name has an `enum` or may be null",
            "A.when.all: no field of this name has an `enum` or may be null",
            "A.when.id: no field of this name has an `enum` or may be null",
            "A.when.one: there is no value `b`",
        ]
    );
}

#[test]
fn a_field_that_may_be_null_has_a_table_too() {
    let types = |rows| {
        format!(
            "Order: {{ enum: [asc] }}\n\
             A:\n  fields: {{ id: uuid | null, tags: 'uuid[] | null', order: Order | null, size?: integer, by?: any }}\n  \
               when: {rows}"
        )
    };
    let fine = "{ id: { uuid: {}, null: {} }, tags: { 'uuid[], null': {} }, order: { asc: {}, null: {} } }";

    assert_eq!(problems_of_types(&types(fine)), NONE);
    assert_eq!(
        problems_of_types(&types(
            "{ id: { string: {} }, order: { Order: {}, asc: {} }, size: { integer: {} } }"
        )),
        [
            "A.when.id: there is no value `string`",
            "A.when.id: `uuid` is missing; without a rule it is `uuid: {}`",
            "A.when.id: `null` is missing; without a rule it is `null: {}`",
            "A.when.order: there is no value `Order`",
            "A.when.order: `null` is missing; without a rule it is `null: {}`",
            "A.when.size: no field of this name has an `enum` or may be null",
        ]
    );
    assert_eq!(
        problems_of_types(&types(
            "{ id: { uuid: { size: absent, by: absent }, null: { tags: absent } } }"
        )),
        ["A.when.id: `tags` is always there"]
    );
}

#[test]
fn at_most_one_names_fields_that_may_be_without_a_value() {
    let fields = "fields: { id: uuid, cursor?: uuid, offset: integer | null }";
    let of = |names| problems_of_types(&format!("A: {{ {fields}, atMostOne: [{names}] }}"));

    assert_eq!(of("cursor, offset"), NONE);
    assert_eq!(
        of("cursor, ofset, id"),
        [
            "A.atMostOne: there is no field `ofset`",
            "A.atMostOne: `id` always has a value",
        ]
    );
    for names in ["cursor", "cursor, cursor", "cursor, offset, cursor"] {
        assert_eq!(
            of(names),
            ["A.atMostOne: name two or more different fields"]
        );
    }
}

#[test]
fn the_fields_of_an_event_have_the_same_rules() {
    let events =
        "resized: { data: Data, subject: id, fields: { id: uuid, size: { type: uuid, min: 1 } } }";

    assert_eq!(
        problems(&[("events", events)]),
        ["resized.size: `min` is only for a number"]
    );
}

#[test]
fn a_schema_that_no_language_can_use_is_refused() {
    let of = |schema| problems_of_types(&format!("Name: {{ schema: {schema} }}\nTag: string"));

    assert_eq!(of("{ type: string, not: { $ref: '#/$defs/Tag' } }"), NONE);
    for (schema, place) in [
        ("{ type: strng }", "/type"),
        ("{ items: { minLength: -1 } }", "/items/minLength"),
        ("{ pattern: '(' }", "/pattern"),
    ] {
        let problems = of(schema);
        let expected = format!("Name: `schema` is not valid at `{place}`: ");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with(&expected), "{problems:?}");
    }
    assert_eq!(
        of("{ $ref: '#/$defs/Tga' }"),
        ["Name: `$ref: #/$defs/Tga` leads to no type"]
    );
}

#[test]
fn a_table_tells_the_text_null_from_null() {
    let types = |mode| {
        format!(
            "Mode: {{ enum: ['null', dark] }}\n\
             A: {{ fields: {{ mode: {mode} }}, when: {{ mode: {{ 'null': {{}}, dark: {{}} }} }} }}"
        )
    };

    assert_eq!(problems_of_types(&types("Mode")), NONE);
    assert_eq!(
        problems_of_types(&types("Mode | null")),
        [
            "A.when.mode: `null` would be the text and null; give the value of the `enum` another name"
        ]
    );
}

/// With C and E, TypeScript calls itself until it stops with an error, and Rust reads the JSON.
#[test]
fn a_schema_names_a_type_only_with_ref() {
    let types = "\
A: { fields: { id: uuid } }
B: { schema: { $ref: '#/$defs/A' } }
C: { schema: { type: array, items: { $dynamicRef: '#/$defs/A' } } }
D: { schema: { $dynamicAnchor: here, items: { $dynamicRef: '#here' } } }
E: { schema: { $recursiveRef: '#' } }";
    assert_eq!(
        problems_of_types(types),
        [
            "C: write `$ref` instead of `$dynamicRef`",
            "D: write `$ref` instead of `$dynamicRef`",
            "E: write `$ref` instead of `$recursiveRef`",
        ]
    );
}
