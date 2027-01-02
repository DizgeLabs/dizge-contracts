//! A value that Rust code made is checked without JSON, and gets the same answer as its JSON.

use std::fmt::Debug;

use dizge_contracts_sample_images::{
    Checked, Draft, ImageError, ImageResizedData, ImageSize, ImageSizeFormat, ImageSource,
    ListImagesQuery, Media, Metadata, Painting, Photo, RenameImageRequest, ResizeJob,
    ResizeJobStatus, SearchAnswer, Sketch, UpdateImageRequest, UploadedFile,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, json};

use crate::records::{ID, TIME};

const WRONG_NAME: &str = "WRONG_FORM: has the wrong form: small letters, digits and hyphens";

fn rename(name: &str) -> RenameImageRequest {
    RenameImageRequest {
        name: name.to_owned(),
        note: None,
    }
}

fn size(width: i64) -> ImageSize {
    ImageSize {
        width,
        height: 480,
        scale: 0.5,
        format: ImageSizeFormat::Png,
        public: true,
        colors: None,
    }
}

fn refused(lines: &[&str]) -> Result<(), String> {
    Err(lines.join("\n"))
}

/// The value is refused with these lines, and so is its JSON.
fn assert_same<T: Checked + Serialize + DeserializeOwned + Debug>(value: &T, lines: &[&str]) {
    assert_eq!(value.check(), refused(lines), "{value:?}");

    let json = serde_json::to_value(value).expect("the value is written");
    let refusal = serde_json::from_value::<T>(json).expect_err("the JSON is refused too");
    assert_eq!(refusal.to_string(), lines.join("\n"), "{value:?}");
}

#[test]
fn the_answer_is_the_same_as_for_the_json() {
    assert_same(&rename("My Beach"), &[&format!("/name: {WRONG_NAME}")]);
    assert_same(
        &UpdateImageRequest {
            name: Some("My Beach".to_owned()),
            caption: Some(Some("ab".to_owned())),
            tags: Some(Some(vec![])),
        },
        &[
            &format!("/name: {WRONG_NAME}"),
            "/caption: TOO_SHORT: needs at least 3 characters",
            "/tags: TOO_FEW: needs at least 1 entry",
        ],
    );
    assert_same(
        &ResizeJob {
            status: ResizeJobStatus::Queued,
            finished_at: Some(TIME.to_owned()),
            error: None,
        },
        &["/finishedAt: DOES_NOT_FIT: has to be null, because of `status`"],
    );
    assert_same(
        &ListImagesQuery {
            status: None,
            cursor: Some("abc".to_owned()),
            page: Some(2),
            before: None,
        },
        &[": DOES_NOT_FIT: only one of `cursor` and `page` may have a value"],
    );
}

/// An object that is read does not know what is around it. One that is checked from the outside does.
#[test]
fn every_mistake_has_its_whole_place() {
    let data = ImageResizedData {
        image_id: "9".to_owned(),
        sizes: vec![size(0), size(640), size(9001)],
    };

    assert_eq!(
        data.check(),
        refused(&[
            "/imageId: WRONG_FORM: is not a uuid",
            "/sizes/0/width: TOO_SMALL: may not be less than 1",
            "/sizes/2/width: TOO_LARGE: may not be more than 9000",
        ])
    );
}

#[test]
fn one_of_several_types_is_checked_with_its_tag() {
    let file = UploadedFile {
        file_name: "beach.png".to_owned(),
    };
    assert_eq!(file.check(), Ok(()));
    assert_eq!(ImageSource::UploadedFile(file).check(), Ok(()));
    assert_eq!(Sketch {}.check(), Ok(()));

    let photo = Photo {
        width: 0,
        metadata: None,
    };
    let problem = ["/width: TOO_SMALL: may not be less than 1"];
    assert_same(&photo, &problem);
    assert_same(&Media::Photo(photo), &problem);
}

#[test]
fn a_value_without_rules_is_always_fine() {
    assert_eq!(ImageError::TooLarge.check(), Ok(()));
    assert_eq!(ImageSizeFormat::Webp.check(), Ok(()));
}

/// Code can make values that JSON cannot have.
#[test]
fn what_cannot_be_written_is_a_mistake_too() {
    let metadata = Metadata {
        camera: "K1".to_owned(),
        lens: None,
        raw: json!(1),
        rest: Map::from_iter([("camera".to_owned(), json!("K2"))]),
    };
    let painting = Painting {
        colors: vec![],
        rest: Map::from_iter([("type".to_owned(), json!("sketch"))]),
    };

    assert_eq!(
        metadata.check(),
        refused(&[": NOT_VALID: `camera` is in `rest`, but the contract names it"])
    );
    assert_eq!(
        painting.check(),
        refused(&[": NOT_VALID: `type` is in `rest`, but the contract names it"])
    );
    for scale in [f64::NAN, f64::INFINITY] {
        let size = ImageSize { scale, ..size(640) };
        assert_eq!(
            size.check(),
            refused(&["/scale: WRONG_TYPE: has to be a number"])
        );
    }
}

/// `Draft` has no rule around its `T`, and `SearchAnswer` has some.
#[test]
fn the_part_that_the_code_chose_is_checked_too() {
    let fine = Draft {
        content: rename("beach"),
        earlier: Some(Some(vec![rename("sea")])),
        preview: size(640),
    };
    assert_eq!(fine.check(), Ok(()));
    let draft = Draft {
        content: rename("My Beach"),
        earlier: Some(Some(vec![rename("sea"), rename("The Sea")])),
        preview: size(0),
    };
    assert_eq!(
        draft.check(),
        refused(&[
            &format!("/content/name: {WRONG_NAME}"),
            &format!("/earlier/1/name: {WRONG_NAME}"),
            "/preview/width: TOO_SMALL: may not be less than 1",
        ])
    );

    let fine = SearchAnswer {
        best: None,
        others: vec![rename("sea")],
        total: 1,
    };
    assert_eq!(fine.check(), Ok(()));
    let answer = SearchAnswer {
        best: Some(rename("My Beach")),
        others: vec![rename("sea"), rename("The Sea")],
        total: -1,
    };
    assert_eq!(
        answer.check(),
        refused(&[
            "/total: TOO_SMALL: may not be less than 0",
            &format!("/best/name: {WRONG_NAME}"),
            &format!("/others/1/name: {WRONG_NAME}"),
        ])
    );
}

#[test]
fn the_value_is_not_in_the_answer() {
    let problem = rename(&"Secret ".repeat(100_000))
        .check()
        .expect_err("it is too long");

    assert!(!problem.contains("Secret"));
    assert!(problem.len() < 200, "{}", problem.len());

    let request = UpdateImageRequest {
        name: Some(ID.to_owned()),
        caption: None,
        tags: None,
    };
    let problem = request.check().expect_err("an id is too long for a name");
    assert!(!problem.contains(ID), "{problem}");
}
