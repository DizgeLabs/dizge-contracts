//! Types that hold themselves. Some JSON of each has to be complete.

use crate::check::NONE;
use crate::rules::problems_of_types;

#[test]
fn a_type_that_always_holds_itself_is_refused() {
    for (types, endless) in [
        ("A: { fields: { a: A } }", &["A"][..]),
        (
            "A: { fields: { b: B } }\nB: { fields: { a: A } }",
            &["A", "B"],
        ),
        (
            "A: { fields: { b: Other } }\nOther: B\nB: { fields: { a: A } }",
            &["A", "B"],
        ),
        ("A: { fields: { a: { type: 'A[]', minItems: 1 } } }", &["A"]),
        (
            "A: { oneOf: [B, C] }\nB: { tag: { type: b }, fields: { a: A } }\n\
             C: { tag: { type: c }, fields: { a: A } }",
            &["B", "C"],
        ),
    ] {
        let expected: Vec<_> = endless
            .iter()
            .map(|name| {
                format!(
                    "{name}: its JSON would never end; let a field of the circle be absent or null"
                )
            })
            .collect();
        assert_eq!(problems_of_types(types), expected, "{types}");
    }
}

#[test]
fn a_type_that_may_be_without_itself_is_fine() {
    for types in [
        "A: { fields: { a?: A } }",
        "A: { fields: { a: A | null } }",
        "A: { fields: { a: 'A[]' } }",
        "A: { fields: { a: { type: 'A[]', minItems: 0 } } }",
        "A: { fields: { b: B } }\nB: { fields: { a: A | null } }",
        "A: { oneOf: [B, C] }\nB: { tag: { type: b }, fields: { a: A } }\n\
         C: { tag: { type: c }, fields: {} }",
        "A: { fields: { a: Any } }\nAny: { schema: { $ref: '#/$defs/A' } }",
    ] {
        assert_eq!(problems_of_types(types), NONE, "{types}");
    }
}
