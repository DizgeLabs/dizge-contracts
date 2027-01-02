//! What `contract.yaml`, `events.yaml`, `errors.yaml` and `headers.yaml` say.

use dizge_contracts_generator::{Choices, Contract, Errors, Events, Headers, Language, from_yaml};

#[test]
fn a_contract_has_a_name_a_version_and_the_types_it_uses() {
    let contract: Contract = from_yaml(
        "contract.yaml",
        "
contract: images
version: 1.10.0
languages: [rust]
doc: Images and their sizes.
use:
  text-search: [SearchRequest, SortOrder]
",
    )
    .expect("the file is valid");

    assert_eq!(contract.name, "images");
    assert_eq!(contract.version.to_string(), "1.10.0");
    assert_eq!(contract.doc.as_deref(), Some("Images and their sizes."));
    assert_eq!(contract.uses["text-search"], ["SearchRequest", "SortOrder"]);
}

#[test]
fn a_contract_may_use_no_other() {
    let contract: Contract = from_yaml(
        "contract.yaml",
        "contract: images\nversion: 1.0.0\nlanguages: [rust]\n",
    )
    .expect("the file is valid");

    assert!(contract.uses.is_empty());
}

#[test]
fn a_contract_names_its_languages() {
    let read = |languages: &str| {
        let yaml = format!("contract: images\nversion: 1.0.0\n{languages}");
        from_yaml::<Contract>("contract.yaml", &yaml)
    };
    let refusal = |languages: &str| read(languages).expect_err("it is not valid").to_string();

    let contract = read("languages: [typescript, rust]").expect("the file is valid");
    let languages: Vec<_> = contract.languages.iter().map(Language::to_string).collect();
    assert_eq!(languages, ["rust", "typescript"]);
    assert!(refusal("").contains("missing field `languages`"));
    assert!(refusal("languages: [python]").contains("unknown variant `python`"));
}

#[test]
fn a_version_has_three_numbers() {
    for version in ["1.0", "'1.0'", "v1.0.0", "1"] {
        let yaml = format!("contract: images\nversion: {version}\nlanguages: [rust]\n");
        let refusal = from_yaml::<Contract>("contract.yaml", &yaml)
            .expect_err("the version is not valid")
            .to_string();

        assert!(refusal.contains("version: "), "{refusal}");
    }
}

#[test]
fn what_belongs_to_another_file_is_refused_in_contract_yaml() {
    for key in [
        "types",
        "operations",
        "events",
        "errors",
        "headers",
        "uses",
        "name",
    ] {
        let yaml = format!("contract: images\nversion: 1.0.0\nlanguages: [rust]\n{key}: {{}}\n");
        let refusal = from_yaml::<Contract>("contract.yaml", &yaml)
            .expect_err("the file is not valid")
            .to_string();

        let expected = format!("unknown field `{key}`");
        assert!(refusal.contains(&expected), "{refusal}");
    }
}

#[test]
fn an_event_describes_its_data() {
    let events: Events = from_yaml(
        "events.yaml",
        "
images.image.resized:
  data: ImageResizedData
  subject: imageId
  doc: The new size is ready.
  fields: { imageId: uuid, width?: integer }
",
    )
    .expect("the file is valid");
    let resized = &events["images.image.resized"];
    let fields = resized.fields.iter().flatten();
    let fields: Vec<_> = fields.map(|(field, _)| field.to_string()).collect();

    assert_eq!(resized.data, "ImageResizedData");
    assert_eq!(resized.subject.as_deref(), Some("imageId"));
    assert_eq!(resized.doc.as_deref(), Some("The new size is ready."));
    assert_eq!(fields, ["imageId", "width?"]);
}

#[test]
fn an_event_says_when_its_data_has_no_subject() {
    let events: Events =
        from_yaml("events.yaml", "a.b: { data: B, subject: null }").expect("the file is valid");
    let refusal = from_yaml::<Events>("events.yaml", "a.b: { data: B }")
        .expect_err("the subject is missing")
        .to_string();

    assert_eq!(events["a.b"].subject, None);
    assert!(events["a.b"].fields.is_none());
    assert!(refusal.contains("missing field `subject`"), "{refusal}");
}

#[test]
fn a_misspelled_key_of_an_event_is_refused() {
    let yaml = "a.b:\n  data: B\n  subject: id\n  fields: {}\n  docs: No.\n";
    let refusal = from_yaml::<Events>("events.yaml", yaml)
        .expect_err("the file is not valid")
        .to_string();

    assert!(refusal.contains("unknown field `docs`"), "{refusal}");
}

#[test]
fn error_codes_are_under_their_status() {
    let errors: Errors = from_yaml(
        "errors.yaml",
        "404:\n  IMAGE_NOT_FOUND: No such image.\n500: [INTERNAL_ERROR]\n",
    )
    .expect("the file is valid");
    let Choices(not_found) = &errors[&404];
    let Choices(internal) = &errors[&500];

    assert_eq!(
        not_found["IMAGE_NOT_FOUND"].as_deref(),
        Some("No such image.")
    );
    assert_eq!(internal["INTERNAL_ERROR"], None);
}

#[test]
fn a_header_says_what_it_holds() {
    let yaml = "x-user-id: { type: uuid, doc: Who is asking. }\nx-size: { type: integer }\n";
    let headers: Headers = from_yaml("headers.yaml", yaml).expect("the file is valid");

    assert_eq!(headers["x-user-id"].type_ref.to_string(), "uuid");
    assert_eq!(headers["x-user-id"].doc.as_deref(), Some("Who is asking."));
    assert_eq!(headers["x-size"].doc, None);

    for (yaml, expected) in [
        ("x-size: { doc: No type. }", "missing field `type`"),
        ("x-size: { type: integer, min: 1 }", "unknown field `min`"),
    ] {
        let refusal = from_yaml::<Headers>("headers.yaml", yaml)
            .expect_err("the file is not valid")
            .to_string();
        assert!(refusal.contains(expected), "{refusal}");
    }
}

#[test]
fn a_status_that_is_no_number_is_refused() {
    from_yaml::<Errors>("errors.yaml", "4xx: [IMAGE_NOT_FOUND]\n")
        .expect_err("the file is not valid");
}
