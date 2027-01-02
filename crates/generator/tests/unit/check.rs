//! The mistakes that `problems_of` finds in contracts that are spelled well.

use dizge_contracts_generator::Language::{Rust, TypeScript};
use dizge_contracts_generator::{Contract, Contracts, Language, from_yaml, problems_of};

/// Each file is `(name, yaml)`. `types` stands for the whole folder.
pub fn contract(name: &str, files: &[(&str, &str)]) -> Contract {
    let header = format!("contract: {name}\nversion: 1.0.0\nlanguages: [rust]\n");
    let mut contract: Contract = from_yaml("contract.yaml", &header).expect("the header is valid");
    for (file, yaml) in files {
        let read = match *file {
            "use" => from_yaml(file, yaml).map(|uses| contract.uses = uses),
            "types" => from_yaml(file, yaml).map(|types| contract.types = types),
            "operations" => from_yaml(file, yaml).map(|read| contract.operations = read),
            "events" => from_yaml(file, yaml).map(|events| contract.events = events),
            "errors" => from_yaml(file, yaml).map(|errors| contract.errors = errors),
            "headers" => from_yaml(file, yaml).map(|read| contract.headers = read),
            _ => panic!("a contract has no file {file}"),
        };
        read.expect("the file is valid");
    }
    contract
}

pub fn problems_in(contracts: Vec<Contract>) -> Vec<String> {
    let contracts: Contracts = contracts
        .into_iter()
        .map(|contract| (contract.name.clone(), contract))
        .collect();
    problems_of(&contracts)
}

/// The problems of one contract, `images`, without its name in front.
pub fn problems(files: &[(&str, &str)]) -> Vec<String> {
    problems_in(vec![contract("images", files)])
        .iter()
        .map(|problem| {
            let problem = problem.strip_prefix("error: images: ");
            problem.expect("the contract is named").to_owned()
        })
        .collect()
}

pub const NONE: [&str; 0] = [];

#[test]
fn a_contract_without_mistakes_has_no_problems() {
    let images = contract(
        "images",
        &[
            ("use", "text-search: [SearchRequest]"),
            (
                "types",
                "ImageDto: { fields: { id: uuid, parent: ImageDto | null, tags: 'Tag[]' } }\nTag: string",
            ),
            (
                "operations",
                "getImage: { http: 'GET /images/{id}', returns: ImageDto }\n\
                 queryImages: { http: 'POST /images', body: SearchRequest, returns: page of ImageDto }",
            ),
            (
                "events",
                "image.resized: { data: ResizedData, subject: id, fields: { id: uuid, tag?: Tag } }",
            ),
            ("errors", "404: [IMAGE_NOT_FOUND]\n409: [IMAGE_LOCKED]"),
            ("headers", "x-image-tag: { type: Tag }"),
        ],
    );
    let query = contract("text-search", &[("types", "SearchRequest: { fields: {} }")]);

    assert_eq!(problems_in(vec![images, query]), NONE);
}

#[test]
fn the_types_of_the_notation_need_no_definition() {
    for name in [
        "string",
        "integer",
        "number",
        "boolean",
        "object",
        "any",
        "uuid",
        "timestamp",
    ] {
        assert_eq!(problems(&[("types", &format!("Alias: {name}"))]), NONE);
    }
}

#[test]
fn a_type_that_does_not_exist_is_found_wherever_it_is_named() {
    let types = "Size: Pixels\nImageDto: { fields: { size: 'Widht[] | null' } }";
    let operations =
        "resize: { http: PUT /a, query: Params, body: Resize, returns: list of Image }";
    let events = "resized: { data: Data, subject: id, fields: { id: Id } }";

    assert_eq!(
        problems(&[
            ("types", types),
            ("operations", operations),
            ("events", events)
        ]),
        [
            "Size: there is no type `Pixels`",
            "ImageDto.size: there is no type `Widht`",
            "resize: there is no type `Params`",
            "resize: there is no type `Resize`",
            "resize: there is no type `Image`",
            "resized.id: there is no type `Id`",
        ]
    );
}

#[test]
fn the_name_of_a_type_is_like_image_dto() {
    let types = "imageDto: uuid\nImage-Dto: uuid\nstring: uuid\nSha256: uuid";
    let events = "resized: { data: resizedData, subject: id, fields: { id: uuid } }";

    assert_eq!(
        problems(&[("types", types), ("events", events)]),
        [
            "imageDto: write `imageDto` like `ImageDto`",
            "Image-Dto: write `Image-Dto` like `ImageDto`",
            "string: write `string` like `ImageDto`",
            "resized: write `resizedData` like `ImageDto`",
        ]
    );
}

#[test]
fn a_field_is_written_once_with_or_without_its_mark() {
    let types = "Page: { fields: { size: integer, size?: integer } }";

    assert_eq!(
        problems(&[("types", types)]),
        ["Page.size: the field is written twice"]
    );
}

#[test]
fn use_names_types_that_the_other_contract_has() {
    let images = contract(
        "images",
        &[
            ("use", "disks: [Disk]\ntext-search: [Query, Sort]"),
            ("types", "Sort: string"),
        ],
    );
    let query = contract("text-search", &[("types", "Sort: string")]);

    assert_eq!(
        problems_in(vec![images, query]),
        [
            "error: images: use: there is no contract `disks`",
            "error: images: use: `text-search` has no type `Query`",
            "error: images: use: this contract has a type `Sort` too",
        ]
    );
}

#[test]
fn a_type_of_another_contract_needs_use() {
    let images = contract("images", &[("types", "Image: { fields: { disk: Disk } }")]);
    let disks = contract("disks", &[("types", "Disk: string")]);

    assert_eq!(
        problems_in(vec![images, disks]),
        ["error: images: Image.disk: there is no type `Disk`"]
    );
}

#[test]
fn contracts_may_not_use_each_other_in_a_circle() {
    let circle = problems_in(vec![
        contract("first", &[("use", "middle: []")]),
        contract("middle", &[("use", "last: []\nfirst: []")]),
        contract("last", &[("use", "first: []")]),
        contract("outside", &[("use", "last: []")]),
    ]);

    assert_eq!(
        circle,
        [
            "error: first: use: the contracts use each other in a circle",
            "error: middle: use: the contracts use each other in a circle",
            "error: last: use: the contracts use each other in a circle",
        ]
    );
}

#[test]
fn a_contract_uses_only_contracts_that_have_its_languages() {
    let problems = |of_images: &[Language], of_paint: &[Language]| {
        let mut images = contract("images", &[("use", "paint: []")]);
        let mut paint = contract("paint", &[]);
        images.languages = of_images.iter().copied().collect();
        paint.languages = of_paint.iter().copied().collect();
        problems_in(vec![images, paint])
    };
    let both = [Rust, TypeScript];

    assert_eq!(problems(&both, &both), NONE);
    assert_eq!(problems(&[Rust], &both), NONE);
    assert_eq!(
        problems(&both, &[Rust]),
        ["error: images: use: `paint` needs `typescript` in its `languages` too"]
    );
    assert_eq!(
        problems(&[Rust], &[TypeScript]),
        ["error: images: use: `paint` needs `rust` in its `languages` too"]
    );
}

#[test]
fn two_operations_may_not_answer_the_same_call() {
    let operations = "listImages: { http: GET /images, returns: list of uuid }\n\
                      addImage: { http: POST /images, returns: uuid }\n\
                      allImages: { http: GET /images, returns: list of uuid }";

    assert_eq!(
        problems(&[("operations", operations)]),
        ["allImages: another operation is `GET /images` too"]
    );
}

#[test]
fn the_data_of_an_event_is_a_new_type() {
    let query = contract("text-search", &[("types", "Query: string")]);
    let event = |data| format!("{{ data: {data}, subject: id, fields: {{ id: uuid }} }}");
    let events = format!(
        "added: {}\nresized: {}\nremoved: {}\nfound: {}",
        event("Changed"),
        event("Changed"),
        event("Image"),
        event("Query")
    );
    let images = contract(
        "images",
        &[
            ("use", "text-search: [Query]"),
            ("types", "Image: string"),
            ("events", &events),
        ],
    );

    assert_eq!(
        problems_in(vec![images, query]),
        [
            "error: images: resized: another event has `Changed` too",
            "error: images: removed: there is another type `Image`",
            "error: images: found: there is another type `Query`",
        ]
    );
}

#[test]
fn the_data_of_an_event_may_be_a_type_with_fields() {
    let types = "Image: { fields: { id: uuid, tag?: string } }\nName: string";
    let of = |events| problems(&[("types", types), ("events", events)]);

    assert_eq!(of("added: { data: Image, subject: id }"), NONE);
    assert_eq!(of("added: { data: Image, subject: null }"), NONE);
    assert_eq!(
        of("added: { data: Image, subject: tag }"),
        ["added: `subject` needs a field with text that is always there"]
    );
    assert_eq!(
        of("added: { data: Image, subject: id }\nresized: { data: Image, subject: id }"),
        ["resized: another event has `Image` too"]
    );
    assert_eq!(
        of("added: { data: Imgae, subject: id }\nnamed: { data: Name, subject: null }"),
        [
            "added: `Imgae` has no `fields`, here or in `types`",
            "named: `Name` has no `fields`, here or in `types`",
        ]
    );
}

#[test]
fn the_subject_of_an_event_is_a_text_that_is_always_there() {
    let refused = [
        "{ id: uuid }",
        "{ of?: uuid }",
        "{ of: uuid | null }",
        "{ of: 'uuid[]' }",
        "{ of: integer }",
        "{ of: Size }",
        "{ of: { enum: [small] } }",
    ];
    let fine = [
        "{ of: uuid }",
        "{ of: string }",
        "{ of: timestamp }",
        "{ of: Name }",
    ];
    let read = |fields| {
        let events = format!("resized: {{ data: Data, subject: of, fields: {fields} }}");
        problems(&[
            ("types", "Size: integer\nName: string"),
            ("events", &events),
        ])
    };

    for fields in refused {
        let expected = "resized: `subject` needs a field with text that is always there";
        assert_eq!(read(fields), [expected], "{fields}");
    }
    for fields in fine {
        assert_eq!(read(fields), NONE, "{fields}");
    }
    assert_eq!(
        read("{ of: Colour }"),
        ["resized.of: there is no type `Colour`"]
    );
}

#[test]
fn the_name_of_an_operation_is_like_list_images() {
    let operations = "ListImages: { http: GET /a, returns: uuid }\n\
                      list-photos: { http: GET /b, returns: uuid }\n\
                      2dImages: { http: GET /c, returns: uuid }\n\
                      list2dImages: { http: GET /d, returns: uuid }";

    assert_eq!(
        problems(&[("operations", operations)]),
        ["ListImages", "list-photos", "2dImages"]
            .map(|name| format!("{name}: write the name like `listImages`"))
    );
}

#[test]
fn an_error_code_is_like_image_not_found() {
    let errors = "404: [imageNotFound, IMAGE-GONE, 2D_IMAGE, _IMAGE, IMAGE_2D]";

    assert_eq!(
        problems(&[("errors", errors)]),
        ["imageNotFound", "IMAGE-GONE", "2D_IMAGE", "_IMAGE"]
            .map(|code| format!("404: write `{code}` like `IMAGE_NOT_FOUND`"))
    );
}

#[test]
fn an_error_code_has_one_status() {
    let errors = "404: [IMAGE_NOT_FOUND]\n410: [IMAGE_GONE, IMAGE_NOT_FOUND]";

    assert_eq!(
        problems(&[("errors", errors)]),
        ["410: `IMAGE_NOT_FOUND` is under another status too"]
    );
}

#[test]
fn the_name_of_a_header_is_in_small_letters() {
    let refused = [
        "X-User-Id",
        "x_user_id",
        "2-x",
        "-x",
        "x-",
        "x--y",
        "x y",
        "ü",
    ];
    for name in refused {
        let headers = format!("'{name}': {{ type: uuid }}");
        let expected = format!("{name}: write the name like `x-user-id`");
        assert_eq!(problems(&[("headers", &headers)]), [expected]);
    }
    for name in ["x-user-id", "etag", "x-2", "x-b3-trace"] {
        let headers = format!("{name}: {{ type: uuid }}");
        assert_eq!(problems(&[("headers", &headers)]), NONE, "{name}");
    }
}

#[test]
fn a_header_holds_one_plain_value() {
    let types = "Size: { type: integer, min: 1 }\nFormat: { enum: [png] }\nTags: 'string[]'\n\
                 Image: { fields: {} }\nMeta: { schema: {} }\nFile: { oneOf: [Photo, Video] }\n\
                 Photo: { tag: { type: photo }, fields: {} }\n\
                 Video: { tag: { type: video }, fields: {} }";
    let read = |held: &str| {
        let headers = format!("x-image: {{ type: {held} }}");
        problems(&[("types", types), ("headers", &headers)])
    };

    let fine = [
        "string",
        "uuid",
        "timestamp",
        "integer",
        "number",
        "boolean",
    ];
    for held in fine.into_iter().chain(["Size", "Format"]) {
        assert_eq!(read(held), NONE, "{held}");
    }
    let refused = ["object", "any", "'string[]'", "uuid | null", "Tags"];
    for held in refused.into_iter().chain(["Image", "Meta", "File"]) {
        let expected = "x-image: a header holds a text, a number, or `true` and `false`";
        assert_eq!(read(held), [expected], "{held}");
    }
    assert_eq!(read("Colour"), ["x-image: there is no type `Colour`"]);
}

#[test]
fn the_name_of_a_contract_is_part_of_a_package_name() {
    for name in ["Images", "big_images", "big images"] {
        assert_eq!(
            problems_in(vec![contract(name, &[])]),
            [format!(
                "error: {name}: contract: write the name like `text-search`"
            )]
        );
    }
    assert_eq!(problems_in(vec![contract("s3-images", &[])]), NONE);
}

#[test]
fn a_name_from_two_contracts_is_refused() {
    let images = contract("images", &[("use", "files: [Id]\nfolders: [Name, Id]")]);
    let files = contract("files", &[("types", "Id: string")]);
    let folders = contract("folders", &[("types", "Id: integer\nName: string")]);

    assert_eq!(
        problems_in(vec![images, files, folders]),
        ["error: images: use: `Id` is there already"]
    );
}
