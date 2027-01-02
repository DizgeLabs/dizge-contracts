//! What a service answers when it refuses a request.

use dizge_contracts_lib::{
    ErrorResponse, FieldError, RuleCode, ValidationFailure, errors, headers,
};
use serde_json::{Map, Value, json};

fn example() -> Value {
    json!({
        "title": "Not Found",
        "status": 404,
        "detail": "Image not found",
        "code": "IMAGE_NOT_FOUND",
        "context": { "resource": "image", "id": "9" },
    })
}

/// The example with another value for one field.
fn example_with(field: &str, value: Value) -> Value {
    let mut answer = example();
    answer[field] = value;
    answer
}

fn read<T: serde::de::DeserializeOwned>(json: &Value) -> Result<T, String> {
    serde_json::from_str(&json.to_string()).map_err(|error| error.to_string())
}

#[test]
fn an_error_is_written_as_it_was_read() {
    for answer in [
        example(),
        example_with("code", json!("A_CODE_OF_ANOTHER_SERVICE_2")),
        example_with("context", json!(null)),
        example_with("context", json!({ "nobody": { "knows": ["this"] } })),
        example_with("status", json!(599)),
    ] {
        assert_eq!(
            read::<ErrorResponse>(&answer).map(|read| json!(read)),
            Ok(answer)
        );
    }
}

/// RFC 9457: who reads an error ignores the fields that it does not know.
#[test]
fn an_error_may_have_more_fields() {
    let answer = example_with("type", json!("https://example.com/errors/image-not-found"));

    let error = read::<ErrorResponse>(&answer).expect("the field is only unknown");
    assert_eq!(error.rest["type"], answer["type"]);
    assert_eq!(json!(error), answer);
}

/// Otherwise the JSON would have the field twice, and each reader would believe another one.
#[test]
fn an_error_with_a_field_of_the_contract_in_the_rest_is_not_written() {
    for field in ["title", "status", "detail", "code", "context"] {
        let mut error = read::<ErrorResponse>(&example()).expect("an error");
        error.rest.insert(field.to_owned(), json!(500));

        let problem = serde_json::to_string(&error).expect_err(field).to_string();
        assert_eq!(
            problem,
            format!("`{field}` is in `rest`, but the contract names it")
        );
    }
}

#[test]
fn an_error_that_breaks_a_rule_is_refused() {
    for (field, value) in [
        ("code", json!("image.not_found")),
        ("code", json!("IMAGE-NOT-FOUND")),
        ("code", json!("9_LIVES")),
        ("code", json!("")),
        ("title", json!("")),
        ("detail", json!(" ")),
        ("detail", json!(null)),
        ("status", json!(200)),
        ("status", json!(600)),
        ("status", json!("404")),
        ("context", json!([])),
        ("context", json!("9")),
    ] {
        let refusal = read::<ErrorResponse>(&example_with(field, value.clone()));
        assert!(refusal.is_err(), "{field}: {value}");
    }
}

#[test]
fn no_field_of_an_error_is_left_out() {
    for field in ["title", "status", "detail", "code", "context"] {
        let mut answer = example();
        let fields = answer.as_object_mut().expect("an object");
        fields.remove(field).expect("the field was there");

        let refusal = read::<ErrorResponse>(&answer).expect_err(field);
        assert!(refusal.contains(field), "{refusal}");
    }
}

#[test]
fn a_validation_failure_fits_into_the_context() {
    let failure = ValidationFailure {
        field_errors: vec![FieldError {
            field: "body.size".to_owned(),
            code: Some(RuleCode::TooSmall.as_str().to_owned()),
            message: "may not be less than 1".to_owned(),
        }],
    };
    let answer = ErrorResponse {
        title: "Unprocessable Content".to_owned(),
        status: errors::VALIDATION_ERROR.status.into(),
        detail: "The request is not valid".to_owned(),
        code: errors::VALIDATION_ERROR.code.to_owned(),
        context: json!(failure).as_object().cloned(),
        rest: Map::new(),
    };

    let context = json!({ "fieldErrors": [
        { "field": "body.size", "code": "TOO_SMALL", "message": "may not be less than 1" },
    ] });
    assert_eq!(json!(answer)["context"], context);
    assert_eq!(read::<ValidationFailure>(&context), Ok(failure));
}

#[test]
fn a_validation_failure_follows_the_same_rules() {
    let with = |field: &str, value: Value| {
        let mut error = json!({ "field": "body", "code": "TOO_LARGE", "message": "too large" });
        error[field] = value;
        read::<ValidationFailure>(&json!({ "fieldErrors": [error] }))
    };

    assert!(with("code", json!(null)).is_ok());
    assert!(read::<ValidationFailure>(&json!({ "fieldErrors": [] })).is_ok());
    for (field, value) in [("field", ""), ("code", "too-large"), ("message", " ")] {
        assert!(with(field, json!(value)).is_err(), "{field}");
    }
}

#[test]
fn each_code_has_its_status() {
    let codes = [
        errors::UNAUTHENTICATED,
        errors::FORBIDDEN,
        errors::NOT_FOUND,
        errors::METHOD_NOT_ALLOWED,
        errors::BODY_TOO_LARGE,
        errors::UNSUPPORTED_MEDIA_TYPE,
        errors::VALIDATION_ERROR,
        errors::INTERNAL_ERROR,
        errors::UNAVAILABLE,
    ];

    assert_eq!(
        codes.map(|error| (error.status, error.code)),
        [
            (401, "UNAUTHENTICATED"),
            (403, "FORBIDDEN"),
            (404, "NOT_FOUND"),
            (405, "METHOD_NOT_ALLOWED"),
            (413, "BODY_TOO_LARGE"),
            (415, "UNSUPPORTED_MEDIA_TYPE"),
            (422, "VALIDATION_ERROR"),
            (500, "INTERNAL_ERROR"),
            (503, "UNAVAILABLE"),
        ]
    );
}

#[test]
fn the_header_of_the_person_has_its_name() {
    assert_eq!(headers::X_USER_ID, "x-user-id");
}
