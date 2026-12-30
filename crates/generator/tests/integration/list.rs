//! What the program prints for the folder of a contract.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

const CONTRACTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../contracts");
const HEADER: (&str, &str) = ("contract.yaml", "contract: images\nversion: '1.0'\n");

fn run(folders: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dizge-contracts-generator"))
        .args(folders)
        .output()
        .expect("the program starts")
}

fn listing_of(folders: &[&str]) -> String {
    let output = run(folders);

    let refusal = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{refusal}");
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}

/// Fails unless the program ended with an error and wrote nothing to stdout.
fn refusal_of(folders: &[&str]) -> String {
    let output = run(folders);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    String::from_utf8(output.stderr).expect("stderr is UTF-8")
}

/// Writes a contract to a folder of its own. Each test gives another name.
fn contract(name: &str, files: &[(&str, &str)]) -> String {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("types")).expect("the folder is writable");
    for (file, yaml) in files {
        fs::write(folder.join(file), yaml).expect("the folder is writable");
    }
    folder.to_str().expect("the path is UTF-8").to_owned()
}

#[test]
fn a_contract_is_listed_with_all_its_parts() {
    let folder = contract(
        "whole",
        &[
            (
                "contract.yaml",
                "contract: images\nversion: '1.0'\nuse: { text-search: [SearchRequest, SortOrder] }\n",
            ),
            (
                "types/ImageDto.yaml",
                "ImageDto: { fields: {} }\nFormat: { enum: [png, webp] }\n",
            ),
            (
                "types/shared.yaml",
                "Tags: string[]\nMeta: { schema: {} }\n",
            ),
            (
                "operations.yaml",
                "listImages: { http: GET /images, returns: page of ImageDto }\n",
            ),
            (
                "events.yaml",
                "images.image.resized: { data: ResizedData, subject: id, fields: {} }\n",
            ),
            ("errors.yaml", "404: [IMAGE_NOT_FOUND, FORMAT_NOT_FOUND]\n"),
        ],
    );

    assert_eq!(
        listing_of(&[&folder]),
        "\
images 1.0
  use text-search: SearchRequest, SortOrder
  type ImageDto: object
  type Format: png, webp
  type Tags: string[]
  type Meta: JSON Schema
  operation listImages: GET /images -> page of ImageDto
  event images.image.resized: ResizedData
  error 404: IMAGE_NOT_FOUND, FORMAT_NOT_FOUND
"
    );
}

#[test]
fn only_contract_yaml_is_required() {
    let folder = contract("small", &[HEADER]);
    fs::remove_dir(format!("{folder}/types")).expect("the folder is empty");

    assert_eq!(listing_of(&[&folder]), "images 1.0\n");
}

#[test]
fn the_types_are_in_the_order_of_the_file_names() {
    let names = ["E", "B", "D", "A", "C", "F"];
    let files = names.map(|name| (format!("types/{name}.yaml"), format!("{name}: uuid\n")));
    let mut written = vec![HEADER];
    written.extend(
        files
            .iter()
            .map(|(file, yaml)| (file.as_str(), yaml.as_str())),
    );

    assert_eq!(
        listing_of(&[&contract("order", &written)]),
        "images 1.0\n  type A: uuid\n  type B: uuid\n  type C: uuid\n  type D: uuid\n  \
         type E: uuid\n  type F: uuid\n"
    );
}

#[test]
fn every_contract_of_the_repository_is_listed() {
    for entry in fs::read_dir(CONTRACTS).expect("the folder exists") {
        let folder = entry.expect("the folder is readable").path();
        let listing = listing_of(&[folder.to_str().expect("the path is UTF-8")]);

        for file in fs::read_dir(folder.join("types")).expect("a contract has types") {
            let path = file.expect("the folder is readable").path();
            let name = path
                .file_stem()
                .expect("a file has a name")
                .to_string_lossy();
            let object = format!("  type {name}: object\n");
            assert!(name == "shared" || listing.contains(&object), "{name}");
        }
    }
}

#[test]
fn several_contracts_are_listed_in_the_order_they_are_named() {
    let one = contract(
        "one",
        &[("contract.yaml", "contract: one\nversion: '1.0'\n")],
    );
    let two = contract(
        "two",
        &[("contract.yaml", "contract: two\nversion: '2.1'\n")],
    );

    assert_eq!(listing_of(&[&two, &one]), "two 2.1\none 1.0\n");
}

#[test]
fn a_mistake_is_shown_with_its_file() {
    for file in [
        "contract.yaml",
        "operations.yaml",
        "events.yaml",
        "errors.yaml",
        "types/A.yaml",
    ] {
        let folder = contract("mistake", &[HEADER, (file, "a: [\n")]);

        let refusal = refusal_of(&[&folder]);

        assert!(refusal.contains(&format!("{folder}/{file}:")), "{refusal}");
    }
}

#[test]
fn a_file_of_another_name_is_refused() {
    let folder = contract("unknown", &[HEADER, ("operation.yaml", "")]);

    assert_eq!(
        refusal_of(&[&folder]),
        format!("error: {folder}/operation.yaml: a contract has no file of this name\n")
    );
}

#[test]
fn a_type_in_two_files_is_refused() {
    let files = [
        HEADER,
        ("types/ImageDto.yaml", "Format: uuid\n"),
        ("types/shared.yaml", "Format: string\n"),
    ];
    let folder = contract("twice", &files);

    assert_eq!(
        refusal_of(&[&folder]),
        format!("error: {folder}/types/shared.yaml: another file already has a type `Format`\n")
    );
}

#[test]
fn a_missing_contract_is_named() {
    let refusal = refusal_of(&["nowhere"]);

    assert!(
        refusal.starts_with("error: nowhere/contract.yaml: "),
        "{refusal}"
    );
}

#[test]
fn a_call_without_a_folder_says_what_is_missing() {
    assert_eq!(refusal_of(&[]), "error: name the folder of a contract\n");
}
