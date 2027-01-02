//! What the program prints for a folder of contracts.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use crate::generate::files_in;

pub const CONTRACTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../contracts");
pub const HEADER: (&str, &str) = (
    "images/contract.yaml",
    "contract: images\nversion: 1.0.0\nlanguages: [rust]\n",
);

pub fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dizge-contracts-generator"))
        .args(arguments)
        .output()
        .expect("the program starts")
}

fn listing_of(folder: &str) -> String {
    let output = run(&[folder]);

    let refusal = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{refusal}");
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}

/// Fails unless the program ended with an error and wrote nothing to stdout.
pub fn refusal_of(arguments: &[&str]) -> String {
    let output = run(arguments);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    String::from_utf8(output.stderr).expect("stderr is UTF-8")
}

/// Writes the files to a folder of their own. Each test gives another name.
pub fn folder(name: &str, files: &[(&str, &str)]) -> String {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the folder is writable");
    for (file, yaml) in files {
        let path = folder.join(file);
        let parent = path.parent().expect("a file is in a folder");
        fs::create_dir_all(parent).expect("the folder is writable");
        fs::write(path, yaml).expect("the folder is writable");
    }
    folder.to_str().expect("the path is UTF-8").to_owned()
}

#[test]
fn contracts_are_listed_with_all_their_parts() {
    let folder = folder(
        "whole",
        &[
            (
                "text-search/contract.yaml",
                "contract: text-search\nversion: 2.1.0\nlanguages: [rust]\n",
            ),
            (
                "text-search/types/shared.yaml",
                "Query: string\nSort: string\n",
            ),
            (
                "images/contract.yaml",
                "contract: images\nversion: 1.0.0\nlanguages: [rust]\nuse: { text-search: [Query, Sort] }\n",
            ),
            (
                "images/types/ImageDto.yaml",
                "ImageDto: { fields: {} }\nFormat: { enum: [png, webp] }\n",
            ),
            (
                "images/types/shared.yaml",
                "Tags: string[]\nMeta: { schema: {} }\nFile: { oneOf: [Image, Video] }\n",
            ),
            (
                "images/types/files/Image.yaml",
                "Image: { tag: { type: image }, fields: {} }\n",
            ),
            (
                "images/types/files/old/Video.yaml",
                "Video: { tag: { type: video }, fields: {} }\n",
            ),
            (
                "images/operations.yaml",
                "listImages: { http: GET /images, returns: page of ImageDto }\n",
            ),
            (
                "images/events.yaml",
                "image.resized: { data: ResizedData, subject: id, fields: { id: uuid } }\n",
            ),
            (
                "images/errors.yaml",
                "404: [IMAGE_NOT_FOUND, FORMAT_NOT_FOUND]\n",
            ),
            ("images/headers.yaml", "x-format: { type: Format }\n"),
        ],
    );

    assert_eq!(
        listing_of(&folder),
        "\
images 1.0.0
  use text-search: Query, Sort
  type ImageDto: object
  type Format: png, webp
  type Image: object
  type Video: object
  type Tags: string[]
  type Meta: JSON Schema
  type File: Image | Video
  operation listImages: GET /images -> page of ImageDto
  event image.resized: ResizedData
  error 404: IMAGE_NOT_FOUND, FORMAT_NOT_FOUND
  header x-format: Format
text-search 2.1.0
  type Query: string
  type Sort: string
"
    );
}

#[test]
fn a_contract_may_be_in_parts() {
    let folder = folder(
        "parts",
        &[
            HEADER,
            ("images/types/shared.yaml", "Name: string\n"),
            ("images/errors.yaml", "404: [IMAGE_NOT_FOUND]\n"),
            (
                "images/albums/types/Album.yaml",
                "Album: { fields: { name: Name } }\n",
            ),
            (
                "images/albums/types/old/Shelf.yaml",
                "Shelf: { fields: {} }\n",
            ),
            (
                "images/albums/operations.yaml",
                "listAlbums: { http: GET /albums, returns: list of Album }\n",
            ),
            (
                "images/albums/errors.yaml",
                "404: [ALBUM_NOT_FOUND]\n409: [ALBUM_NOT_EMPTY]\n",
            ),
            ("images/albums/headers.yaml", "x-album: { type: Name }\n"),
            ("images/tags/headers.yaml", "x-tag: { type: uuid }\n"),
            (
                "images/tags/events.yaml",
                "images.tag.added: { data: Tagged, subject: null, fields: {} }\n",
            ),
        ],
    );

    assert_eq!(
        listing_of(&folder),
        "\
images 1.0.0
  type Album: object
  type Shelf: object
  type Name: string
  operation listAlbums: GET /albums -> list of Album
  event images.tag.added: Tagged
  error 404: ALBUM_NOT_FOUND, IMAGE_NOT_FOUND
  error 409: ALBUM_NOT_EMPTY
  header x-album: Name
  header x-tag: uuid
"
    );
}

#[test]
fn a_part_has_the_files_of_a_contract_and_no_others() {
    for file in ["contract.yaml", "Album.yaml", "albums/types/Album.yaml"] {
        let file = format!("images/albums/{file}");
        let folder = folder("part", &[HEADER, (&file, "Album: string\n")]);

        let refusal = refusal_of(&[&folder]);

        let known = "a contract has no file of this name";
        assert!(refusal.ends_with(&format!("{known}\n")), "{refusal}");
        assert!(refusal.contains("/images/albums/"), "{refusal}");
    }
}

#[test]
fn a_name_in_two_parts_is_refused() {
    for (file, yaml, name) in [
        ("types/A.yaml", "Size: string\n", "a type `Size`"),
        (
            "operations.yaml",
            "get: { http: GET /a, returns: uuid }\n",
            "an operation `get`",
        ),
        (
            "events.yaml",
            "a.b: { data: Data, subject: null, fields: {} }\n",
            "an event `a.b`",
        ),
        (
            "errors.yaml",
            "404: [NOT_FOUND]\n",
            "an error code `NOT_FOUND`",
        ),
        (
            "headers.yaml",
            "x-tag: { type: uuid }\n",
            "a header `x-tag`",
        ),
    ] {
        let (first, second) = (format!("images/a/{file}"), format!("images/b/{file}"));
        let folder = folder("twice-in-parts", &[HEADER, (&first, yaml), (&second, yaml)]);

        assert_eq!(
            refusal_of(&[&folder]),
            format!("error: {folder}/{second}: another file already has {name}\n")
        );
    }
}

#[test]
fn only_contract_yaml_is_required() {
    assert_eq!(listing_of(&folder("small", &[HEADER])), "images 1.0.0\n");
}

#[test]
fn a_folder_without_a_contract_is_fine() {
    assert_eq!(listing_of(&folder("none", &[(".gitkeep", "")])), "");
}

#[test]
fn the_types_are_in_the_order_of_the_file_names() {
    let names = ["E", "B", "D", "A", "C", "F"];
    let files = names.map(|name| {
        (
            format!("images/types/{name}.yaml"),
            format!("{name}: uuid\n"),
        )
    });
    let mut written = vec![HEADER];
    written.extend(files.iter().map(|(file, yaml)| (&**file, &**yaml)));

    assert_eq!(
        listing_of(&folder("order", &written)),
        "images 1.0.0\n  type A: uuid\n  type B: uuid\n  type C: uuid\n  type D: uuid\n  \
         type E: uuid\n  type F: uuid\n"
    );
}

#[test]
fn the_contracts_of_the_repository_have_no_problems() {
    let listing = listing_of(CONTRACTS);

    for contract in fs::read_dir(CONTRACTS).expect("the folder exists") {
        let contract = contract.expect("the folder is readable").path();
        if contract.ends_with(".gitkeep") {
            continue;
        }
        let files = files_in(&contract).into_keys();
        for file in files.filter(|file| file.contains("types/")) {
            let name = Path::new(&file).file_stem().expect("a file has a name");
            let name = name.to_string_lossy();
            let named = format!("  type {name}: ");
            assert!(name == "shared" || listing.contains(&named), "{file}");
        }
    }
}

#[test]
fn every_problem_is_shown_at_once() {
    let types = "Image: { fields: { size: Pixels, format: Fromat } }\n";
    let folder = folder("problems", &[HEADER, ("images/types/Image.yaml", types)]);

    assert_eq!(
        refusal_of(&[&folder]),
        "error: images: Image.size: there is no type `Pixels`\n\
         error: images: Image.format: there is no type `Fromat`\n"
    );
}

#[test]
fn a_mistake_is_shown_with_its_file() {
    for file in [
        "contract.yaml",
        "operations.yaml",
        "events.yaml",
        "errors.yaml",
        "headers.yaml",
        "types/A.yaml",
    ] {
        let file = format!("images/{file}");
        let folder = folder("mistake", &[HEADER, (&file, "a: [\n")]);

        let refusal = refusal_of(&[&folder]);

        assert!(refusal.contains(&format!("{folder}/{file}:")), "{refusal}");
    }
}

#[test]
fn a_file_of_another_name_is_refused() {
    let folder = folder("unknown", &[HEADER, ("images/operation.yaml", "")]);

    assert_eq!(
        refusal_of(&[&folder]),
        format!("error: {folder}/images/operation.yaml: a contract has no file of this name\n")
    );
}

#[test]
fn a_type_in_two_files_is_refused() {
    let files = [
        HEADER,
        ("images/types/ImageDto.yaml", "Format: uuid\n"),
        ("images/types/files/shared.yaml", "Format: string\n"),
    ];
    let folder = folder("twice", &files);

    assert_eq!(
        refusal_of(&[&folder]),
        format!(
            "error: {folder}/images/types/files/shared.yaml: another file already has a type `Format`\n"
        )
    );
}

#[test]
fn a_folder_has_the_name_of_its_contract() {
    let folder = folder("renamed", &[("pictures/contract.yaml", HEADER.1)]);

    assert_eq!(
        refusal_of(&[&folder]),
        format!("error: {folder}/pictures: the contract in it is named `images`\n")
    );
}

#[test]
fn a_missing_folder_is_named() {
    let refusal = refusal_of(&["nowhere"]);

    assert!(refusal.starts_with("error: nowhere: "), "{refusal}");
}

#[test]
fn a_call_without_a_folder_says_what_is_missing() {
    assert_eq!(refusal_of(&[]), "error: name the folder of the contracts\n");
}
