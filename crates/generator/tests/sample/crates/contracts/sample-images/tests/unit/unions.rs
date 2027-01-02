//! `oneOf` is an enum. The tag of a record says which variant it is.

use dizge_contracts_sample_images::{
    CreateImageRequest, Drawing, Link, Media, Painting, Photo, Sketch,
};
use serde_json::{Value, json};

use crate::records::{read, refusal_of, with, without};

fn photo() -> Value {
    json!({ "type": "photo", "width": 640 })
}

fn painting() -> Value {
    json!({ "type": "painting", "colors": ["red"], "frame": "oak" })
}

fn link() -> Value {
    json!({ "url": "https://a.b/c" })
}

/// One thing that only this type has. A type that the contract gets later does not compile here.
fn about(media: Media) -> String {
    match media {
        Media::Photo(photo) => photo.width.to_string(),
        Media::Drawing(Drawing::Sketch(Sketch {})) => "a sketch".to_owned(),
        Media::Drawing(Drawing::Painting(painting)) => painting.colors.join(" and "),
        Media::Link(link) => link.url,
    }
}

#[test]
fn each_type_is_read_as_itself() {
    for (record, expected) in [
        (photo(), "640"),
        (json!({ "type": "sketch" }), "a sketch"),
        (painting(), "red"),
        (link(), "https://a.b/c"),
    ] {
        assert_eq!(about(read(&record)), expected);
    }
}

#[test]
fn a_type_is_written_with_its_tag() {
    let photo = Photo {
        width: 640,
        metadata: None,
    };
    let sketch = Drawing::Sketch(Sketch {});

    assert_eq!(json!(photo), json!({ "type": "photo", "width": 640 }));
    assert_eq!(json!(Media::Drawing(sketch)), json!({ "type": "sketch" }));
}

#[test]
fn a_type_of_a_union_is_read_on_its_own_too() {
    let painting: Painting = read(&painting());
    assert_eq!(painting.rest["frame"], "oak");
    assert!(!painting.rest.contains_key("type"));

    let mut twice = painting;
    twice.rest.insert("type".to_owned(), json!("sketch"));
    let problem = serde_json::to_string(&twice).expect_err("the tag is there already");
    assert!(problem.to_string().starts_with("`type` is in `rest`"));

    read::<Photo>(&photo());
    read::<Sketch>(&json!({ "type": "sketch" }));
    read::<Drawing>(&json!({ "type": "sketch" }));
    read::<Link>(&link());

    let refusal = refusal_of::<Photo>(&with(photo(), &json!({ "type": "sketch" })));
    assert_eq!(refusal, "/type: UNKNOWN_VALUE: has to be photo");
    let refusal = refusal_of::<Photo>(&without(photo(), "type"));
    assert_eq!(refusal, "/type: MISSING: is required");
    let refusal = refusal_of::<Drawing>(&photo());
    assert_eq!(
        refusal,
        "/type: UNKNOWN_VALUE: has to be one of: sketch, painting"
    );
}

#[test]
fn a_record_with_a_wrong_tag_is_refused() {
    for tag in [json!("foto"), json!("drawing"), json!(null), json!(7)] {
        let refusal = refusal_of::<Media>(&with(photo(), &json!({ "type": tag })));
        assert_eq!(
            refusal, "/type: UNKNOWN_VALUE: has to be one of: photo, sketch, painting",
            "{tag}"
        );
    }
}

#[test]
fn a_record_without_a_tag_is_the_type_that_has_none() {
    let refusal = refusal_of::<Media>(&without(photo(), "type"));

    let mut problems: Vec<_> = refusal.lines().collect();
    problems.sort_unstable();
    assert_eq!(
        problems,
        [
            "/url: MISSING: is required",
            "/width: UNKNOWN_FIELD: is not in the contract",
        ]
    );
}

#[test]
fn a_refusal_names_only_the_mistakes_of_the_type_that_was_meant() {
    let refusal = refusal_of::<Media>(&json!({ "type": "photo", "url": "https://a.b/c" }));

    let mut problems: Vec<_> = refusal.lines().collect();
    problems.sort_unstable();
    assert_eq!(
        problems,
        [
            "/url: UNKNOWN_FIELD: is not in the contract",
            "/width: MISSING: is required",
        ]
    );
}

#[test]
fn a_union_in_a_record_is_checked_too() {
    let request = |media: Value| json!({ "name": "beach", "media": media });

    let read: CreateImageRequest = read(&request(painting()));
    assert_eq!(about(read.media), "red");
    for media in [json!(null), json!([]), json!("photo"), json!({})] {
        refusal_of::<CreateImageRequest>(&request(media));
    }
    let refusal = refusal_of::<CreateImageRequest>(&request(with(photo(), &json!({ "width": 0 }))));
    assert_eq!(refusal, "/width: TOO_SMALL: may not be less than 1");
    for width in [json!("640"), json!(null), json!(1.5)] {
        let photo = with(photo(), &json!({ "width": width }));
        let refusal = refusal_of::<CreateImageRequest>(&request(photo));
        assert_eq!(refusal, "/width: WRONG_TYPE: has to be a whole number");
    }
}
