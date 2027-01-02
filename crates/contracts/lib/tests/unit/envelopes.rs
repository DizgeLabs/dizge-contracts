//! What a service answers when all is well: one value, or one page of a list.

use dizge_contracts_lib::{Checked, DataResponse, PageInfo, PagedResponse};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Image {
    id: u32,
}

fn page() -> Value {
    json!({ "number": 2, "size": 2, "total": 5, "totalPages": 3 })
}

fn read<T: DeserializeOwned>(json: &Value) -> Result<T, String> {
    serde_json::from_str(&json.to_string()).map_err(|error| error.to_string())
}

#[test]
fn a_value_is_written_as_it_was_read() {
    let answer = json!({ "data": { "id": 9 } });

    let image = DataResponse {
        data: Image { id: 9 },
    };
    assert_eq!(json!(image), answer);
    assert_eq!(read(&answer), Ok(image));
}

#[test]
fn a_page_is_written_as_it_was_read() {
    let answer = json!({ "data": [{ "id": 9 }, { "id": 10 }], "page": page() });

    let images = PagedResponse {
        data: vec![Image { id: 9 }, Image { id: 10 }],
        page: PageInfo {
            number: 2,
            size: 2,
            total: 5,
            total_pages: 3,
        },
    };
    assert_eq!(json!(images), answer);
    assert_eq!(read(&answer), Ok(images));
}

/// A service only writes its answers, so its types need no `Deserialize`.
#[test]
fn a_type_that_can_only_be_written_is_enough() {
    #[derive(Serialize)]
    struct Shown<'a> {
        name: &'a str,
    }

    let data = Shown { name: "beach" };
    assert_eq!(
        json!(DataResponse { data }),
        json!({ "data": { "name": "beach" } })
    );
}

#[test]
fn a_value_may_be_null_but_not_absent() {
    let nothing = DataResponse::<Option<Image>> { data: None };

    assert_eq!(read(&json!({ "data": null })), Ok(nothing));
    for answer in [json!({}), json!([null]), json!(null)] {
        assert!(read::<DataResponse<Option<Image>>>(&answer).is_err());
    }
}

#[test]
fn a_page_is_not_read_as_a_value() {
    let answer = json!({ "data": [], "page": page() });

    let refusal = read::<DataResponse<Value>>(&answer).expect_err("it is a page");
    assert!(refusal.contains("unknown field `page`"), "{refusal}");
}

/// The value is read where it stands, so nothing is lost on the way to its type.
#[test]
fn a_value_is_read_as_if_nothing_were_around_it() {
    let borrowed: DataResponse<&str> =
        serde_json::from_str(r#"{ "data": "beach" }"#).expect("the text is in the JSON");
    assert_eq!(borrowed.data, "beach");

    let large = DataResponse { data: u128::MAX };
    let json = serde_json::to_string(&large).expect("it is a number");
    assert_eq!(serde_json::from_str(&json).ok(), Some(large));
}

#[test]
fn a_field_that_is_there_twice_is_refused() {
    fn assert_twice<T: DeserializeOwned>(json: &str, field: &str) {
        let refusal = serde_json::from_str::<T>(json)
            .err()
            .map(|it| it.to_string());
        let refusal = refusal.expect(json);
        let expected = format!("duplicate field `{field}`");
        assert!(refusal.starts_with(&expected), "{refusal}");
    }

    assert_twice::<DataResponse<Image>>(r#"{ "data": { "id": 1, "id": 2 } }"#, "id");
    assert_twice::<DataResponse<Image>>(r#"{ "data": { "id": 1 }, "data": null }"#, "data");
    let page = r#"{ "data": [], "page": { "number": 1, "number": 2 } }"#;
    assert_twice::<PagedResponse<Image>>(page, "number");
}

#[test]
fn the_type_of_the_value_refuses_what_it_does_not_know() {
    let refusal = read::<DataResponse<Image>>(&json!({ "data": { "id": "9" } }));
    assert!(refusal.expect_err("a text").contains("expected u32"));
}

#[test]
fn a_page_may_be_empty() {
    for (number, total, total_pages) in [(1, 0, 0), (9, 5, 3)] {
        let page =
            json!({ "number": number, "size": 2, "total": total, "totalPages": total_pages });
        let answer = json!({ "data": [], "page": page });
        assert!(
            read::<PagedResponse<Image>>(&answer).is_ok(),
            "page {number}"
        );
    }
}

#[test]
fn a_page_that_breaks_a_rule_is_refused() {
    for (field, value) in [
        ("number", json!(0)),
        ("size", json!(0)),
        ("total", json!(-1)),
        ("totalPages", json!(-1)),
        ("totalPages", json!(null)),
        ("next", json!(3)),
    ] {
        let mut answer = json!({ "data": [], "page": page() });
        answer["page"][field] = value;
        assert!(read::<PagedResponse<Value>>(&answer).is_err(), "{field}");
    }
    for data in [json!(null), json!({ "id": 9 })] {
        let answer = json!({ "data": data, "page": page() });
        assert!(read::<PagedResponse<Value>>(&answer).is_err(), "{data}");
    }
}

/// An answer that stays inside of the program is checked as well, with what the service put into it.
#[test]
fn an_answer_is_checked_with_its_value() {
    /// No JSON could hold it on the way.
    struct Large(u128);

    impl Checked for Large {
        fn check(&self) -> Result<(), String> {
            if self.0 == u128::MAX {
                return Ok(());
            }
            Err("/number: TOO_SMALL: is not the largest".to_owned())
        }
    }

    let page = |number| PageInfo {
        number,
        size: 2,
        total: 5,
        total_pages: 3,
    };
    let data = Large(u128::MAX);
    assert_eq!(DataResponse { data }.check(), Ok(()));
    let answer = PagedResponse {
        data: vec![Large(u128::MAX), Large(1)],
        page: page(0),
    };
    assert_eq!(
        answer.check(),
        Err([
            "/data/1/number: TOO_SMALL: is not the largest",
            "/page/number: TOO_SMALL: may not be less than 1",
        ]
        .join("\n"))
    );
}
