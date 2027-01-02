//! What a record holds: its fields, null and absent, lists and other objects.

use std::fmt::Debug;

use dizge_contracts_sample_images::{
    Checked, CreateImageRequest, FilterByTag, Folder, ImageDto, ImageError, ImageResizedData,
    ImageSize, ImageSizeFormat, ImageStatus, ImageVersion, ListImagesQuery, Metadata, OddNames,
    OddNamesSelf, PreviewRequest, ResizeAttempt, SearchImagesRequest, UpdateImageRequest,
};
use dizge_contracts_sample_text_search::{SearchOrder, SearchRequest};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub const ID: &str = "0190b0c8-1111-7000-8000-000000000001";
pub const TIME: &str = "2026-12-31T09:00:00.204518Z";

pub fn size() -> Value {
    json!({ "width": 640, "height": 480, "scale": 0.5, "format": "png", "public": true })
}

/// An image with every size ready.
pub fn image() -> Value {
    json!({
        "imageId": ID,
        "name": "beach",
        "status": "done",
        "uploadedAt": TIME,
        "startedAt": TIME,
        "finishedAt": TIME,
        "error": null,
        "folderId": null,
        "folderName": null,
        "sizes": [size()],
        "tags": ["sea", "sun"],
    })
}

/// The record with other values in the fields that `changes` names.
pub fn with(mut record: Value, changes: &Value) -> Value {
    for (field, value) in changes.as_object().expect("an object") {
        record[field] = value.clone();
    }
    record
}

pub fn without(mut record: Value, field: &str) -> Value {
    let fields = record.as_object_mut().expect("an object");
    fields.remove(field).expect("the field was there");
    record
}

/// Reads the record. Fails when it is not written back as it was, or when it is checked once more and refused.
pub fn read<T: DeserializeOwned + Serialize + Checked>(record: &Value) -> T {
    let text = record.to_string();
    let read: T = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{text}: {error}"));
    assert_eq!(read.check(), Ok(()), "{text}");
    let written = serde_json::to_value(&read).expect("the record is written");
    assert_eq!(written, *record);
    read
}

pub fn refusal_of<T: DeserializeOwned + Debug>(record: &Value) -> String {
    let read = serde_json::from_value::<T>(record.clone());
    let refusal = read.expect_err(&format!("{record} is refused"));
    refusal.to_string()
}

#[test]
fn a_record_is_written_as_it_was_read() {
    let search = json!({ "text": "sea", "order": "newest" });
    let photo = json!({ "type": "photo", "width": 640 });

    read::<ImageDto>(&image());
    read::<ImageSize>(&with(size(), &json!({ "colors": ["red", "blue"] })));
    read::<ResizeAttempt>(&json!({ "error": "timeout", "retryAt": TIME }));
    read::<CreateImageRequest>(&json!({ "name": "beach", "media": photo }));
    read::<PreviewRequest>(&json!({ "kind": "any", "media": photo, "size": size() }));
    read::<ListImagesQuery>(&json!({ "status": "paused", "page": 2 }));
    read::<SearchImagesRequest>(&json!({ "search": search, "without": ["sun", "sand"] }));
    read::<FilterByTag>(&json!({ "tag": "sea" }));
    read::<ImageResizedData>(&json!({ "imageId": ID, "sizes": [] }));
}

#[test]
fn each_field_has_its_type() {
    let read: ImageDto = read(&with(
        image(),
        &json!({ "folderId": ID, "folderName": "2026", "position": 3 }),
    ));

    assert_eq!(read.image_id, ID);
    assert_eq!(read.status, ImageStatus::Done);
    assert_eq!(read.finished_at.as_deref(), Some(TIME));
    assert_eq!(read.error, None);
    assert_eq!(read.position, Some(3));
    assert_eq!(read.tags, Some(vec!["sea".to_owned(), "sun".to_owned()]));
    let size = &read.sizes[0];
    assert_eq!((size.width, size.height, size.public), (640, 480, true));
    assert!((size.scale - 0.5).abs() < f64::EPSILON);
    assert_eq!(size.format, ImageSizeFormat::Png);
}

#[test]
fn a_type_of_another_contract_is_the_type_of_its_package() {
    let search = json!({ "text": "sea", "order": "oldest" });
    let read: SearchImagesRequest = read(&json!({ "search": search }));

    let expected = SearchRequest {
        text: "sea".to_owned(),
        order: Some(SearchOrder::Oldest),
    };
    assert_eq!(read.search, expected);
}

#[test]
fn a_field_that_may_be_null_is_still_required() {
    for field in ["imageId", "folderId", "error", "tags", "sizes"] {
        let refusal = refusal_of::<ImageDto>(&without(image(), field));
        assert_eq!(refusal, format!("missing field `{field}`"));
    }
    let refusal = refusal_of::<Metadata>(&json!({ "camera": "K1" }));
    assert_eq!(refusal, "missing field `raw`");
}

#[test]
fn a_name_that_the_contract_does_not_have_is_refused() {
    let field = refusal_of::<ImageDto>(&with(image(), &json!({ "color": "red" })));
    let value = refusal_of::<ImageDto>(&with(image(), &json!({ "status": "lost" })));
    let in_a_list = with(size(), &json!({ "format": "gif" }));
    let in_a_list = refusal_of::<ImageDto>(&with(image(), &json!({ "sizes": [in_a_list] })));

    assert!(field.starts_with("unknown field `color`"), "{field}");
    assert!(value.starts_with("unknown variant `lost`"), "{value}");
    assert!(
        in_a_list.starts_with("unknown variant `gif`"),
        "{in_a_list}"
    );
}

#[test]
fn a_value_of_another_kind_is_refused() {
    for changes in [
        json!({ "imageId": 7 }),
        json!({ "imageId": null }),
        json!({ "status": 1 }),
        json!({ "sizes": size() }),
        json!({ "sizes": [null] }),
        json!({ "tags": "sea" }),
        json!({ "tags": ["sea", 7] }),
        json!({ "sizes": [with(size(), &json!({ "width": 1.5 }))] }),
        json!({ "sizes": [with(size(), &json!({ "width": "640" }))] }),
        json!({ "sizes": [with(size(), &json!({ "scale": "1" }))] }),
        json!({ "sizes": [with(size(), &json!({ "public": "yes" }))] }),
    ] {
        let refusal = refusal_of::<ImageDto>(&with(image(), &changes));
        assert!(
            refusal.starts_with("invalid type: "),
            "{changes}: {refusal}"
        );
    }
}

#[test]
fn a_list_is_not_an_object() {
    let refusal = refusal_of::<FilterByTag>(&json!(["sea"]));

    assert_eq!(
        refusal,
        "invalid type: sequence, expected struct FilterByTag"
    );
}

#[test]
fn absent_and_null_are_two_things() {
    let absent: UpdateImageRequest = read(&json!({}));
    let null: UpdateImageRequest = read(&json!({ "caption": null, "tags": null }));
    let filled: UpdateImageRequest = read(&json!({ "caption": "Sea" }));

    assert_eq!((absent.caption, absent.tags), (None, None));
    assert_eq!((null.caption, null.tags), (Some(None), Some(None)));
    assert_eq!(filled.caption, Some(Some("Sea".to_owned())));

    let refusal = refusal_of::<UpdateImageRequest>(&json!({ "name": null }));
    assert!(refusal.starts_with("invalid type: null"), "{refusal}");
}

#[test]
fn an_object_may_hold_objects_of_its_own_type() {
    let folder = |name: &str, folders: Value, ids: Value| -> Value {
        json!({ "name": name, "folders": folders, "imageIds": ids })
    };
    let beach = folder("beach", json!([]), json!([ID, ID]));
    let read: Folder = read(&folder("2026", json!([beach]), json!(null)));

    assert_eq!(read.image_ids, None);
    let ids = read.folders[0].image_ids.as_deref();
    assert_eq!(ids, Some(&[ID.to_owned(), ID.to_owned()][..]));

    let broken = folder("beach", json!([]), json!(["7"]));
    let refusal = refusal_of::<Folder>(&folder("2026", json!([broken]), json!(null)));
    assert_eq!(refusal, "/imageIds/0: WRONG_FORM: is not a uuid");
}

#[test]
fn an_object_may_be_in_a_field_of_its_own_type() {
    let first = json!({ "imageId": ID, "madeFrom": null });
    let read: ImageVersion = read(&json!({ "imageId": ID, "madeFrom": first }));

    let first = read.made_from.expect("the first version");
    assert_eq!((&*first.image_id, first.made_from), (ID, None));

    let broken = json!({ "imageId": "7", "madeFrom": null });
    let refusal = refusal_of::<ImageVersion>(&json!({ "imageId": ID, "madeFrom": broken }));
    assert_eq!(refusal, "/imageId: WRONG_FORM: is not a uuid");
}

#[test]
fn a_value_of_an_enum_is_only_a_text() {
    for status in [json!({ "queued": null }), json!(["queued"])] {
        let refusal = refusal_of::<ImageDto>(&with(image(), &json!({ "status": status })));
        assert!(refusal.starts_with("invalid type: "), "{refusal}");
    }
}

#[test]
fn a_value_of_an_enum_knows_its_text() {
    const QUEUED: &str = ImageStatus::Queued.as_str();

    assert_eq!(QUEUED, "queued");
    assert_eq!(ImageError::TooLarge.as_str(), "too-large");
    for value in [
        OddNamesSelf::Self_,
        OddNamesSelf::_2,
        OddNamesSelf::LowLight,
    ] {
        assert_eq!(json!(value), value.as_str());
    }
}

#[test]
fn an_open_object_keeps_the_fields_that_the_contract_does_not_name() {
    let raw = json!([1, { "a": null }]);
    let written = json!({ "camera": "K1", "lens": { "mm": 35 }, "raw": raw, "zoom": 2 });
    let read: Metadata = read(&written);

    assert_eq!(read.raw, raw);
    assert_eq!(read.lens.as_ref().map(|lens| &lens["mm"]), Some(&json!(35)));
    assert_eq!(read.rest.len(), 1);
    assert_eq!(read.rest["zoom"], 2);

    let refusal = refusal_of::<Metadata>(&with(written, &json!({ "lens": [35] })));
    assert!(refusal.starts_with("invalid type: sequence"), "{refusal}");
}

#[test]
fn a_name_that_rust_cannot_write_has_another_one() {
    let read: OddNames = read(&json!({
        "type": "sea",
        "self": "2",
        "2x": true,
        "x-image.id": ID,
        "imageURL": "https://a.b/c",
        "constructor": "me",
    }));

    assert_eq!((&*read.type_, read._2x), ("sea", true));
    assert_eq!(read.x_image_id.as_deref(), Some(ID));
    assert_eq!(read.image_url, "https://a.b/c");
    assert_eq!(read.self_, OddNamesSelf::_2);
    for (value, name) in [
        (OddNamesSelf::Self_, json!("self")),
        (OddNamesSelf::LowLight, json!("low-light")),
    ] {
        assert_eq!(json!(value), name);
    }
    assert_eq!(json!(ImageError::TooLarge), "too-large");
}
