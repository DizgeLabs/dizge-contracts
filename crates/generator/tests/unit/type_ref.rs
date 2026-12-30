//! The name of a type, as a field writes it.

use dizge_contracts_generator::TypeRef;

fn read(written: &str) -> TypeRef {
    written.to_owned().try_into().expect("this is a type")
}

#[test]
fn a_type_may_be_a_list_or_null() {
    let forms = ["uuid", "uuid[]", "uuid | null", "uuid[] | null"].map(|written| {
        let type_ref = read(written);
        (type_ref.name, type_ref.list, type_ref.nullable)
    });

    let uuid = || "uuid".to_owned();
    assert_eq!(
        forms,
        [
            (uuid(), false, false),
            (uuid(), true, false),
            (uuid(), false, true),
            (uuid(), true, true),
        ]
    );
}

#[test]
fn a_type_is_shown_as_it_is_written() {
    for written in ["Sha256", "Color[]", "Color | null", "Color[] | null"] {
        assert_eq!(read(written).to_string(), written);
    }
}

#[test]
fn a_text_that_is_no_type_is_refused() {
    for written in [
        "",
        "uuid|null",
        "uuid | nul",
        "null | uuid",
        "uuid []",
        "uuid[][]",
        "uuid?",
        "[]",
    ] {
        let error = TypeRef::try_from(written.to_owned()).expect_err("this is no type");

        assert!(
            error.to_string().contains(&format!("`{written}`")),
            "{error}"
        );
    }
}
