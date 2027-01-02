//! What the package knows about the HTTP API, the events and the error codes.

use dizge_contracts_sample_images::{
    ImageResizedData, OddNames, Photo, errors, headers, operations, schemas,
};
use serde_json::{Value, json};

use crate::records::{ID, read, size};

#[test]
fn an_operation_has_its_method_and_its_path() {
    let written = [
        operations::LIST_IMAGES,
        operations::CREATE_IMAGE,
        operations::GET_IMAGE,
        operations::UPDATE_IMAGE,
        operations::DELETE_IMAGE,
        operations::REPLACE_METADATA,
        operations::SEARCH_IMAGES,
        operations::LIST_FOLDERS,
    ];

    assert_eq!(
        written.map(|operation| format!("{} {}", operation.method, operation.path)),
        [
            "GET /images",
            "POST /images",
            "GET /images/{imageId}",
            "PATCH /images/{imageId}",
            "DELETE /images/{imageId}",
            "PUT /images/{imageId}/metadata",
            "POST /images/search",
            "GET /folders",
        ]
    );
}

#[test]
fn an_error_code_has_the_status_of_its_answer() {
    let written = [
        errors::IMAGE_NOT_FOUND,
        errors::FOLDER_NOT_FOUND,
        errors::IMAGE_NAME_TAKEN,
        errors::FOLDER_NOT_EMPTY,
    ];

    assert_eq!(
        written.map(|error| (error.code, error.status)),
        [
            ("IMAGE_NOT_FOUND", 404),
            ("FOLDER_NOT_FOUND", 404),
            ("IMAGE_NAME_TAKEN", 409),
            ("FOLDER_NOT_EMPTY", 409),
        ]
    );
}

#[test]
fn a_header_has_its_name() {
    const NAMES: [&str; 2] = [headers::IDEMPOTENCY_KEY, headers::X_IMAGES_LEFT];

    assert_eq!(NAMES, ["idempotency-key", "x-images-left"]);
}

/// What a service does with the `type` and the `data` of an event.
fn subject_of(event: &str, data: &Value) -> Option<String> {
    match event {
        ImageResizedData::TYPE => Some(read::<ImageResizedData>(data).subject().to_owned()),
        OddNames::TYPE => Some(read::<OddNames>(data).subject().to_owned()),
        Photo::TYPE => {
            read::<Photo>(data);
            None
        }
        other => panic!("no event {other}"),
    }
}

#[test]
fn the_data_of_an_event_is_found_by_the_type_of_the_event() {
    let resized = json!({ "imageId": ID, "sizes": [size()] });
    let photo = json!({ "type": "photo", "width": 640 });
    let names =
        json!({ "type": "sea", "self": "self", "2x": false, "imageURL": "", "constructor": "" });

    let subject = subject_of("images.image.resized", &resized);
    assert_eq!(subject.as_deref(), Some(ID));
    assert_eq!(subject_of("images.photo.added", &photo), None);
    let subject = subject_of("images.names.changed", &names);
    assert_eq!(subject.as_deref(), Some("sea"));
}

#[test]
fn a_package_has_the_schema_of_each_contract_it_uses() {
    let schemas = schemas();

    let files: Vec<_> = schemas.keys().copied().collect();
    assert_eq!(files, ["sample-images.json", "sample-text-search.json"]);
    let types = ["ImageDto", "SearchRequest"];
    for (schema, name) in schemas.values().zip(types) {
        let schema: Value = serde_json::from_str(schema).expect("the schema is JSON");
        assert!(schema["$defs"][name].is_object(), "{name}");
    }
}
