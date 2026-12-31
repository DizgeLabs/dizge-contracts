//! The rules that a type of Rust cannot say. The reader checks them with the JSON Schema.

use std::fmt::Debug;

use dizge_contracts_sample_images::{
    ImageDto, ImagePlace, ImageSize, ListImagesQuery, PreviewRequest, ResizeAttempt,
    SearchImagesRequest, UpdateImageRequest,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::records::{ID, TIME, image, read, refusal_of, size, with};

/// The record is fine with each of the changes.
fn assert_fine<T: DeserializeOwned + Serialize>(record: &Value, changes: &[Value]) {
    for changes in changes {
        read::<T>(&with(record.clone(), changes));
    }
}

/// Each of the changes breaks one rule. The refusal starts with the text next to it.
fn assert_refused<T: DeserializeOwned + Debug>(record: &Value, cases: &[(Value, &str)]) {
    for (changes, problem) in cases {
        let refusal = refusal_of::<T>(&with(record.clone(), changes));
        assert!(refusal.starts_with(problem), "{changes}: {refusal}");
        assert_eq!(refusal.lines().count(), 1, "{changes}: {refusal}");
    }
}

#[test]
fn a_number_stays_between_its_limits() {
    let fine = [
        json!({ "width": 1, "height": 9000 }),
        json!({ "scale": 0.0 }),
        json!({ "scale": 4.0 }),
    ];
    assert_fine::<ImageSize>(&size(), &fine);
    assert_refused::<ImageSize>(
        &size(),
        &[
            (json!({ "width": 0 }), "/width: 0 is less than the minimum"),
            (json!({ "height": 9001 }), "/height: 9001 is greater than"),
            (json!({ "scale": -0.1 }), "/scale: -0.1 is less than"),
            (json!({ "scale": 4.1 }), "/scale: 4.1 is greater than"),
        ],
    );
}

#[test]
fn a_text_has_a_length_and_a_pattern() {
    // A wave is one character, though it takes two units in JavaScript and four bytes in Rust.
    let waves = "🌊".repeat(9);
    let fine = [
        json!({ "name": "beach-2026", "caption": "Sea" }),
        json!({ "name": "a".repeat(20), "caption": waves }),
    ];
    assert_fine::<UpdateImageRequest>(&json!({}), &fine);
    assert_refused::<UpdateImageRequest>(
        &json!({}),
        &[
            (
                json!({ "name": "My beach" }),
                "/name: \"My beach\" does not match",
            ),
            (
                json!({ "name": "beach\n" }),
                "/name: \"beach\\n\" does not match",
            ),
            (
                json!({ "name": "a".repeat(21) }),
                "/name: \"aaaaaaaaaaaaaaaaaaaaa\" is longer",
            ),
            (
                json!({ "caption": "🌊🌊" }),
                "/caption: \"🌊🌊\" is shorter",
            ),
            (
                json!({ "caption": "ten waves!" }),
                "/caption: \"ten waves!\" is longer",
            ),
        ],
    );
}

#[test]
fn a_text_that_is_not_blank_has_more_than_white_space() {
    for blank in ["   ", "\t\r\n", "\u{a0}\u{2003}\u{3000}"] {
        let refusal = refusal_of::<UpdateImageRequest>(&json!({ "caption": blank }));
        assert!(refusal.starts_with("/caption: "), "{blank:?}: {refusal}");
        assert!(refusal.contains("does not match"), "{blank:?}: {refusal}");
    }
    assert_fine::<UpdateImageRequest>(&json!({}), &[json!({ "caption": "  a  " })]);
}

#[test]
fn a_list_has_a_length_and_no_value_twice() {
    let fine = [
        json!({ "colors": ["red"] }),
        json!({ "colors": ["red", "blue"] }),
    ];
    assert_fine::<ImageSize>(&size(), &fine);
    assert_refused::<ImageSize>(
        &size(),
        &[
            (json!({ "colors": [] }), "/colors: [] has less than 1 item"),
            (
                json!({ "colors": ["a", "b", "c"] }),
                "/colors: [\"a\",\"b\",\"c\"] has more than 2",
            ),
            (
                json!({ "colors": ["a", "a"] }),
                "/colors: [\"a\",\"a\"] has non-unique elements",
            ),
        ],
    );
    assert_refused::<ImageDto>(
        &image(),
        &[
            (json!({ "tags": [] }), "/tags: [] has less than 1 item"),
            (
                json!({ "tags": ["sea", "s"] }),
                "/tags/1: \"s\" is shorter than 2",
            ),
            (
                json!({ "tags": ["sea", "seahorses"] }),
                "/tags/1: \"seahorses\" is longer than 8",
            ),
        ],
    );
}

#[test]
fn a_uuid_and_a_timestamp_have_one_form() {
    let fine = [
        json!({ "imageId": ID.replace("0190b0c8", "0190B0C8") }),
        json!({ "uploadedAt": "2026-12-31T09:00:00Z" }),
        json!({ "uploadedAt": "2026-12-31T23:59:59.5+03:00" }),
    ];
    assert_fine::<ImageDto>(&image(), &fine);
    for (field, text) in [
        ("imageId", "7".to_owned()),
        ("imageId", ID.replace('-', "")),
        ("imageId", ID.replacen('-', "", 1)),
        ("imageId", format!("{{{ID}}}")),
        ("uploadedAt", "tomorrow".to_owned()),
        ("uploadedAt", "2026-12-31".to_owned()),
        ("uploadedAt", "2026-12-31T09:00:00".to_owned()),
        ("uploadedAt", "2026-13-31T09:00:00Z".to_owned()),
        ("uploadedAt", "2026-12-31T24:00:00Z".to_owned()),
        ("uploadedAt", "2026-12-31T09:00:00.1234567Z".to_owned()),
        ("uploadedAt", "2026-12-31 09:00:00Z".to_owned()),
    ] {
        let refusal = refusal_of::<ImageDto>(&with(image(), &json!({ field: text })));
        let expected = format!("/{field}: {text:?} does not match");
        assert!(refusal.starts_with(&expected), "{refusal}");
    }
}

#[test]
fn a_value_decides_what_other_fields_hold() {
    let waiting = json!({ "startedAt": null, "finishedAt": null });
    let failed = json!({ "status": "failed", "error": "timeout", "startedAt": null });
    let fine = [
        with(waiting.clone(), &json!({ "status": "queued" })),
        with(waiting, &json!({ "status": "paused" })),
        json!({ "status": "resizing", "finishedAt": null }),
        failed.clone(),
    ];
    assert_fine::<ImageDto>(&image(), &fine);
    assert_refused::<ImageDto>(
        &image(),
        &[
            (
                json!({ "status": "queued", "startedAt": null }),
                "/finishedAt: ",
            ),
            (
                json!({ "status": "paused", "finishedAt": null }),
                "/startedAt: ",
            ),
            (json!({ "status": "resizing" }), "/finishedAt: "),
            (
                json!({ "startedAt": null }),
                "/startedAt: null is not of type \"string\"",
            ),
            (
                json!({ "error": "timeout" }),
                "/error: \"timeout\" is not of type \"null\"",
            ),
            (json!({ "status": "failed" }), "/error: null is not one of"),
            (
                with(failed, &json!({ "finishedAt": null })),
                "/finishedAt: null is not of type",
            ),
        ],
    );
}

#[test]
fn a_field_that_a_table_describes_is_there() {
    let place = json!({ "folderId": null });
    assert_fine::<ImagePlace>(&place, &[json!({ "folderId": ID, "position": 3 })]);
    assert_refused::<ImagePlace>(
        &place,
        &[
            (
                json!({ "folderId": ID }),
                ": \"position\" is a required property",
            ),
            (json!({ "position": 3 }), "/position: "),
        ],
    );
}

#[test]
fn null_decides_what_other_fields_hold() {
    let in_a_folder = json!({ "folderId": ID, "folderName": "2026" });
    let fine = [
        in_a_folder.clone(),
        with(in_a_folder.clone(), &json!({ "position": 0 })),
    ];
    assert_fine::<ImageDto>(&image(), &fine);
    assert_refused::<ImageDto>(
        &image(),
        &[
            (json!({ "position": 3 }), "/position: "),
            (
                json!({ "folderName": "2026" }),
                "/folderName: \"2026\" is not of type \"null\"",
            ),
            (
                json!({ "folderId": ID }),
                "/folderName: null is not of type \"string\"",
            ),
            (
                with(in_a_folder, &json!({ "position": -1 })),
                "/position: -1 is less than",
            ),
        ],
    );

    let attempt = json!({ "error": null, "retryAt": null });
    let fine = [
        json!({}),
        json!({ "error": "unreadable" }),
        json!({ "error": "too-large" }),
        json!({ "error": "too-large", "retryAt": TIME }),
        json!({ "error": "timeout", "retryAt": TIME }),
    ];
    assert_fine::<ResizeAttempt>(&attempt, &fine);
    assert_refused::<ResizeAttempt>(
        &attempt,
        &[
            (json!({ "retryAt": TIME }), "/retryAt: "),
            (
                json!({ "error": "unreadable", "retryAt": TIME }),
                "/retryAt: ",
            ),
            (
                json!({ "error": "timeout" }),
                "/retryAt: null is not of type \"string\"",
            ),
        ],
    );
}

#[test]
fn a_value_decides_which_type_of_a_union_a_field_holds() {
    let photo = json!({ "type": "photo", "width": 640 });
    let sketch = json!({ "type": "sketch" });
    let painting = json!({ "type": "painting", "colors": [] });
    let link = json!({ "url": "https://a.b/c" });
    let request = json!({ "kind": "any", "media": null });
    let fine = [
        json!({ "kind": "photo", "media": photo, "size": size() }),
        json!({ "kind": "drawing", "media": sketch }),
        json!({ "kind": "drawing", "media": painting }),
        json!({ "media": link }),
        json!({ "kind": "none" }),
    ];
    assert_fine::<PreviewRequest>(&request, &fine);
    assert_refused::<PreviewRequest>(
        &request,
        &[
            (
                json!({ "kind": "photo" }),
                "/media: null is not of type \"object\"",
            ),
            (json!({ "kind": "drawing", "media": photo }), "/media"),
            (
                json!({ "kind": "drawing", "media": link }),
                "/media: \"type\" is a required",
            ),
            (json!({ "kind": "none", "media": photo }), "/media: "),
            (json!({ "kind": "none", "size": size() }), "/size: "),
        ],
    );

    let refusal = refusal_of::<PreviewRequest>(&json!({ "kind": "photo", "media": sketch }));
    assert!(
        refusal.contains("/media/type: \"photo\" was expected"),
        "{refusal}"
    );
}

#[test]
fn at_most_one_of_some_fields_has_a_value() {
    let fine = [
        json!({}),
        json!({ "cursor": "a" }),
        json!({ "page": 1 }),
        json!({ "before": TIME }),
        json!({ "cursor": "a", "before": null }),
    ];
    assert_fine::<ListImagesQuery>(&json!({}), &fine);
    for two in [
        json!({ "cursor": "a", "page": 1 }),
        json!({ "cursor": "a", "before": TIME }),
        json!({ "page": 1, "before": TIME }),
    ] {
        let refusal = refusal_of::<ListImagesQuery>(&two);
        assert!(refusal.starts_with(": {"), "{refusal}");
    }
}

#[test]
fn a_type_in_json_schema_is_checked_in_a_record() {
    let request = json!({ "search": { "text": "sea" } });
    let fine = [
        json!({ "filter": null }),
        json!({ "filter": { "tag": "sea" } }),
        json!({ "filter": [{ "tag": "sea" }, [{ "tag": "sun" }]] }),
    ];
    assert_fine::<SearchImagesRequest>(&request, &fine);
    assert_refused::<SearchImagesRequest>(
        &request,
        &[
            (json!({ "filter": "sea" }), "/filter: "),
            (json!({ "filter": { "tag": "s" } }), "/filter: "),
            (json!({ "filter": [[{ "tag": 7 }]] }), "/filter: "),
        ],
    );
}

#[test]
fn a_type_of_another_contract_is_checked_too() {
    let request = json!({ "search": { "text": "sea" } });
    assert_refused::<SearchImagesRequest>(
        &request,
        &[
            (
                json!({ "search": { "text": " " } }),
                "/text: \" \" does not match",
            ),
            (
                json!({ "without": ["sun", ""] }),
                "/without/1: \"\" does not match",
            ),
            (
                json!({ "search": { "text": "sea", "order": "best" } }),
                "unknown variant `best`",
            ),
        ],
    );
}

#[test]
fn an_object_in_a_list_is_checked_too() {
    let sizes = json!([size(), with(size(), &json!({ "width": 0 }))]);
    let refusal = refusal_of::<ImageDto>(&with(image(), &json!({ "sizes": sizes })));

    assert_eq!(refusal, "/width: 0 is less than the minimum of 1");
}

#[test]
fn every_problem_is_named_at_once() {
    let refusal = refusal_of::<ImageSize>(&with(size(), &json!({ "width": 0, "scale": 5.0 })));

    let mut places: Vec<_> = refusal
        .lines()
        .filter_map(|line| line.split(": ").next())
        .collect();
    places.sort_unstable();
    assert_eq!(places, ["/scale", "/width"]);
}
