//! The rules that a type of Rust cannot say. The reader checks them with the JSON Schema.

use std::fmt::Debug;

use dizge_contracts_sample_images::{
    Checked, Folder, ImageDto, ImagePlace, ImageSize, ListImagesQuery, Photo, PreviewRequest,
    ResizeAttempt, SearchImagesRequest, UpdateImageRequest,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::records::{ID, TIME, image, read, refusal_of, size, with};

/// The record is fine with each of the changes.
fn assert_fine<T: DeserializeOwned + Serialize + Checked>(record: &Value, changes: &[Value]) {
    for changes in changes {
        read::<T>(&with(record.clone(), changes));
    }
}

/// Each of the changes breaks one rule. The refusal is the text next to it.
fn assert_refused<T: DeserializeOwned + Debug>(record: &Value, cases: &[(Value, &str)]) {
    for (changes, problem) in cases {
        let refusal = refusal_of::<T>(&with(record.clone(), changes));
        assert_eq!(refusal, *problem, "{changes}");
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
            (
                json!({ "width": 0 }),
                "/width: TOO_SMALL: may not be less than 1",
            ),
            (
                json!({ "height": 9001 }),
                "/height: TOO_LARGE: may not be more than 9000",
            ),
            (
                json!({ "scale": -0.1 }),
                "/scale: TOO_SMALL: may not be less than 0",
            ),
            (
                json!({ "scale": 4.1 }),
                "/scale: TOO_LARGE: may not be more than 4",
            ),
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
                "/name: WRONG_FORM: has the wrong form: small letters, digits and hyphens",
            ),
            (
                json!({ "name": "beach\n" }),
                "/name: WRONG_FORM: has the wrong form: small letters, digits and hyphens",
            ),
            (
                json!({ "name": "a".repeat(21) }),
                "/name: TOO_LONG: may have at most 20 characters",
            ),
            (
                json!({ "caption": "🌊🌊" }),
                "/caption: TOO_SHORT: needs at least 3 characters",
            ),
            (
                json!({ "caption": "ten waves!" }),
                "/caption: TOO_LONG: may have at most 9 characters",
            ),
        ],
    );
}

#[test]
fn a_text_that_is_not_blank_has_more_than_white_space() {
    for blank in ["   ", "\t\r\n", "\u{a0}\u{2003}\u{3000}"] {
        let refusal = refusal_of::<UpdateImageRequest>(&json!({ "caption": blank }));
        assert_eq!(
            refusal, "/caption: NOT_BLANK: may not be blank",
            "{blank:?}"
        );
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
            (
                json!({ "colors": [] }),
                "/colors: TOO_FEW: needs at least 1 entry",
            ),
            (
                json!({ "colors": ["a", "b", "c"] }),
                "/colors: TOO_MANY: may have at most 2 entries",
            ),
            (
                json!({ "colors": ["a", "a"] }),
                "/colors: NOT_UNIQUE: has an entry twice",
            ),
        ],
    );
    assert_refused::<ImageDto>(
        &image(),
        &[
            (
                json!({ "tags": [] }),
                "/tags: TOO_FEW: needs at least 1 entry",
            ),
            (
                json!({ "tags": ["sea", "s"] }),
                "/tags/1: TOO_SHORT: needs at least 2 characters",
            ),
            (
                json!({ "tags": ["sea", "seahorses"] }),
                "/tags/1: TOO_LONG: may have at most 8 characters",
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
        let kind = if field == "imageId" {
            "uuid"
        } else {
            "timestamp"
        };
        let expected = format!("/{field}: WRONG_FORM: is not a {kind}");
        assert_eq!(refusal, expected, "{text}");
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
                "/finishedAt: DOES_NOT_FIT: has to be null, because of `status`",
            ),
            (
                json!({ "status": "paused", "finishedAt": null }),
                "/startedAt: DOES_NOT_FIT: has to be null, because of `status`",
            ),
            (
                json!({ "status": "resizing" }),
                "/finishedAt: DOES_NOT_FIT: has to be null, because of `status`",
            ),
            (
                json!({ "startedAt": null }),
                "/startedAt: DOES_NOT_FIT: has to be a text, because of `status`",
            ),
            (
                json!({ "error": "timeout" }),
                "/error: DOES_NOT_FIT: has to be null, because of `status`",
            ),
            (
                json!({ "status": "failed" }),
                "/error: DOES_NOT_FIT: has to be one of: too-large, unreadable, timeout, because of `status`",
            ),
            (
                with(failed, &json!({ "finishedAt": null })),
                "/finishedAt: DOES_NOT_FIT: has to be a text, because of `status`",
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
                "/position: MISSING: is required, because of `folderId`",
            ),
            (
                json!({ "position": 3 }),
                "/position: DOES_NOT_FIT: has to be left out, because of `folderId`",
            ),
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
            (
                json!({ "position": 3 }),
                "/position: DOES_NOT_FIT: has to be left out, because of `folderId`",
            ),
            (
                json!({ "folderName": "2026" }),
                "/folderName: DOES_NOT_FIT: has to be null, because of `folderId`",
            ),
            (
                json!({ "folderId": ID }),
                "/folderName: DOES_NOT_FIT: has to be a text, because of `folderId`",
            ),
            (
                with(in_a_folder, &json!({ "position": -1 })),
                "/position: TOO_SMALL: may not be less than 0",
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
            (
                json!({ "retryAt": TIME }),
                "/retryAt: DOES_NOT_FIT: has to be null, because of `error`",
            ),
            (
                json!({ "error": "unreadable", "retryAt": TIME }),
                "/retryAt: DOES_NOT_FIT: has to be null, because of `error`",
            ),
            (
                json!({ "error": "timeout" }),
                "/retryAt: DOES_NOT_FIT: has to be a text, because of `error`",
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
                "/media: DOES_NOT_FIT: has to be an object, because of `kind`",
            ),
            (
                json!({ "kind": "drawing", "media": photo }),
                "/media/type: DOES_NOT_FIT: has to be one of: sketch, painting, because of `kind`",
            ),
            (
                json!({ "kind": "drawing", "media": link }),
                "/media/type: MISSING: is required, because of `kind`",
            ),
            (
                json!({ "kind": "none", "media": photo }),
                "/media: DOES_NOT_FIT: has to be null, because of `kind`",
            ),
            (
                json!({ "kind": "none", "size": size() }),
                "/size: DOES_NOT_FIT: has to be left out, because of `kind`",
            ),
        ],
    );

    let refusal = refusal_of::<PreviewRequest>(&json!({ "kind": "photo", "media": sketch }));
    let expected = "/media/type: DOES_NOT_FIT: has to be photo, because of `kind`";
    assert!(refusal.lines().any(|line| line == expected), "{refusal}");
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
    for (two, [first, second]) in [
        (json!({ "cursor": "a", "page": 1 }), ["cursor", "page"]),
        (
            json!({ "cursor": "a", "before": TIME }),
            ["cursor", "before"],
        ),
        (json!({ "page": 1, "before": TIME }), ["page", "before"]),
    ] {
        let refusal = refusal_of::<ListImagesQuery>(&two);
        let expected =
            format!(": DOES_NOT_FIT: only one of `{first}` and `{second}` may have a value");
        assert_eq!(refusal, expected);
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
    for filter in [json!("sea"), json!({ "tag": "s" }), json!([[{ "tag": 7 }]])] {
        let refusal =
            refusal_of::<SearchImagesRequest>(&with(request.clone(), &json!({ "filter": filter })));
        let expected = "/filter: NOT_VALID: breaks a rule of the contract";
        assert_eq!(refusal, expected, "{filter}");
    }
}

#[test]
fn a_type_of_another_contract_is_checked_too() {
    let request = json!({ "search": { "text": "sea" } });
    assert_refused::<SearchImagesRequest>(
        &request,
        &[
            (
                json!({ "search": { "text": " " } }),
                "/text: NOT_BLANK: may not be blank",
            ),
            (
                json!({ "without": ["sun", ""] }),
                "/without/1: NOT_BLANK: may not be blank",
            ),
        ],
    );
    let search = json!({ "search": { "text": "sea", "order": "best" } });
    let refusal = refusal_of::<SearchImagesRequest>(&search);
    assert!(refusal.starts_with("unknown variant `best`"), "{refusal}");
}

#[test]
fn an_object_in_a_list_is_checked_too() {
    let sizes = json!([size(), with(size(), &json!({ "width": 0 }))]);
    let refusal = refusal_of::<ImageDto>(&with(image(), &json!({ "sizes": sizes })));

    assert_eq!(refusal, "/width: TOO_SMALL: may not be less than 1");
}

#[test]
fn a_value_may_break_two_rules() {
    let refusal = refusal_of::<UpdateImageRequest>(&json!({ "caption": " " }));

    let mut problems: Vec<_> = refusal.lines().collect();
    problems.sort_unstable();
    assert_eq!(
        problems,
        [
            "/caption: NOT_BLANK: may not be blank",
            "/caption: TOO_SHORT: needs at least 3 characters",
        ]
    );
}

/// The `when` table asks for a timestamp too. It is said once that this is none.
#[test]
fn a_mistake_of_the_value_itself_is_named_once() {
    let refusal = refusal_of::<ImageDto>(&with(image(), &json!({ "startedAt": "today" })));

    assert_eq!(refusal, "/startedAt: WRONG_FORM: is not a timestamp");
}

/// It may be long, or a password.
#[test]
fn a_refusal_does_not_repeat_the_value() {
    let long = "Hunter2: ".repeat(100_000);

    let refusal = refusal_of::<UpdateImageRequest>(&json!({ "name": long, "caption": long }));
    assert_eq!(refusal.lines().count(), 3, "{}", refusal.len());
    assert!(!refusal.contains("Hunter2"));
    assert!(refusal.len() < 200);

    let refusal = refusal_of::<Photo>(&json!({ "type": long, "width": long }));
    assert_eq!(refusal.lines().count(), 2, "{}", refusal.len());
    assert!(!refusal.contains("Hunter2"));
}

/// The name of an unknown field comes from the sender.
#[test]
fn a_name_from_outside_does_not_break_the_line() {
    let refusal =
        |name: &str| refusal_of::<Photo>(&json!({ "type": "photo", "width": 1, name: 1 }));

    for (name, place) in [
        ("color", "/color"),
        ("a/b", "/a~1b"),
        ("a\n/b: TOO_LONG: c", "/a?~1b? TOO_LONG? c"),
    ] {
        let expected = format!("{place}: UNKNOWN_FIELD: is not in the contract");
        assert_eq!(refusal(name), expected);
    }
    assert!(refusal(&"a".repeat(1_000_000)).len() < 300);
}

/// This would take minutes if each mistake was compared with all the others.
#[test]
fn a_long_list_of_mistakes_is_named_quickly() {
    let ids = vec!["7"; 200_000];
    let refusal = refusal_of::<Folder>(&json!({ "name": "a", "folders": [], "imageIds": ids }));

    assert_eq!(refusal.lines().count(), ids.len());
    assert!(refusal.ends_with("/imageIds/199999: WRONG_FORM: is not a uuid"));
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
