//! The constants of every package have the types of this one, and the types of every package its trait.

mod checked;

use dizge_contract_types::{ErrorCode, Operation};
use dizge_contracts_lib::errors as lib;
use dizge_contracts_sample_images::{errors as images, operations};

/// Stands for a library that answers the errors of any service.
fn answer(error: ErrorCode) -> String {
    format!("{} {}", error.status, error.code)
}

#[test]
fn one_function_takes_the_error_codes_of_every_package() {
    const IMAGE_TOO_OLD: ErrorCode = ErrorCode {
        code: "IMAGE_TOO_OLD",
        status: 410,
    };

    assert_eq!(
        [lib::NOT_FOUND, images::IMAGE_NOT_FOUND, IMAGE_TOO_OLD].map(answer),
        ["404 NOT_FOUND", "404 IMAGE_NOT_FOUND", "410 IMAGE_TOO_OLD"]
    );
}

#[test]
fn a_package_has_the_type_of_its_error_codes() {
    let error: lib::ErrorCode = images::IMAGE_NOT_FOUND;
    let same: images::ErrorCode = error;

    assert_eq!(same, images::IMAGE_NOT_FOUND);
}

#[test]
fn a_code_with_another_status_is_another_error() {
    let own = |status| ErrorCode {
        code: "NOT_FOUND",
        status,
    };

    assert_eq!(own(404), lib::NOT_FOUND);
    assert_ne!(own(410), lib::NOT_FOUND);
}

#[test]
fn one_function_takes_the_operations_of_every_package() {
    let call = |operation: Operation| format!("{} {}", operation.method, operation.path);

    assert_eq!(call(operations::LIST_IMAGES), "GET /images");
}
