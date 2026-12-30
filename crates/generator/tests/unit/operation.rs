//! What `operations.yaml` says, and the mistakes it is refused for.

use dizge_contracts_generator::{Envelope, Http, Method, Operations, Returns, from_yaml};

fn read(yaml: &str) -> Operations {
    from_yaml("operations.yaml", yaml).expect("the file is valid")
}

fn refusal_of(yaml: &str) -> String {
    from_yaml::<Operations>("operations.yaml", yaml)
        .expect_err("the file is not valid")
        .to_string()
}

#[test]
fn an_operation_names_its_types() {
    let operations = read(
        "
resizeImage:
  http: POST /images/{imageId}/resize
  query: ResizeParams
  body: ResizeRequest
  returns: ImageDto
  doc: Keeps the original.
",
    );
    let resize = &operations["resizeImage"];
    let types = [&resize.query, &resize.body].map(|type_ref| {
        let type_ref = type_ref.as_ref().expect("the operation has both");
        type_ref.to_string()
    });

    assert_eq!(types, ["ResizeParams", "ResizeRequest"]);
    assert_eq!(resize.doc.as_deref(), Some("Keeps the original."));
}

#[test]
fn an_operation_needs_only_http_and_returns() {
    let operations = read("getImage: { http: 'GET /images/{imageId}', returns: ImageDto }");
    let get = &operations["getImage"];

    assert!(get.query.is_none() && get.body.is_none() && get.doc.is_none());
    assert!(refusal_of("getImage: { http: GET /images }").contains("missing field `returns`"));
    assert!(refusal_of("getImage: { returns: ImageDto }").contains("missing field `http`"));
}

#[test]
fn http_is_a_method_and_a_path() {
    let methods = [
        ("GET", Method::Get),
        ("POST", Method::Post),
        ("PUT", Method::Put),
        ("PATCH", Method::Patch),
        ("DELETE", Method::Delete),
    ];
    for (name, method) in methods {
        let written = format!("{name} /images/{{imageId}}");
        let http = Http::try_from(written.clone()).expect("this is a method and a path");

        assert_eq!(http.method, method);
        assert_eq!(http.path, "/images/{imageId}");
        assert_eq!(http.to_string(), written);
    }
}

#[test]
fn a_text_that_is_no_method_and_path_is_refused() {
    for written in [
        "",
        "GET",
        "/images",
        "get /images",
        "FETCH /images",
        "GET images",
        "GET  /images",
        "GET /images list",
    ] {
        let error = Http::try_from(written.to_owned()).expect_err("this is no method and path");

        assert_eq!(
            error.to_string(),
            format!("`{written}` is not a method and a path, such as `GET /images/{{imageId}}`")
        );
    }
}

#[test]
fn an_answer_is_a_type_or_several() {
    let answers = [
        ("ImageDto", Envelope::Data),
        ("list of ImageDto", Envelope::List),
        ("page of ImageDto", Envelope::Page),
        ("cursor of ImageDto", Envelope::Cursor),
    ];
    for (written, envelope) in answers {
        let returns = Returns::try_from(written.to_owned()).expect("this is an answer");

        assert_eq!(returns.envelope, envelope);
        assert_eq!(returns.name, "ImageDto");
        assert_eq!(returns.to_string(), written);
    }
}

#[test]
fn a_text_that_is_no_answer_is_refused() {
    for written in [
        "",
        "pages of ImageDto",
        "page of",
        "page of ",
        "page ImageDto",
        "ImageDto[]",
        "ImageDto | null",
        "page of ImageDto[]",
        "page of list of ImageDto",
    ] {
        let error = Returns::try_from(written.to_owned()).expect_err("this is no answer");

        assert!(
            error.to_string().starts_with(&format!("`{written}` is")),
            "{error}"
        );
    }
}

#[test]
fn a_mistake_is_refused_with_its_place() {
    let key = refusal_of("getImage:\n  http: GET /images\n  return: ImageDto\n");
    let http = refusal_of("getImage:\n  http: GTE /images\n  returns: ImageDto\n");
    let returns = refusal_of("getImage:\n  http: GET /images\n  returns: pages of ImageDto\n");

    assert!(key.contains("unknown field `return`"), "{key}");
    assert!(key.contains("operations.yaml:3:3"), "{key}");
    assert!(http.contains("operations.yaml:2:9"), "{http}");
    assert!(returns.contains("operations.yaml:3:12"), "{returns}");
}
