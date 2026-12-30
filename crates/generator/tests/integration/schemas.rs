//! The JSON Schemas that the program writes.

use std::collections::BTreeMap;
use std::fs;

use crate::list::{CONTRACTS, HEADER, folder, refusal_of, run};

const SCHEMAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../schemas");

/// The text of each file, by its name.
fn files_in(folder: &str) -> BTreeMap<String, String> {
    let files = fs::read_dir(folder).expect("the folder exists");
    files
        .map(|file| {
            let path = file.expect("the folder is readable").path();
            let name = path.file_name().expect("a file has a name");
            let text = fs::read_to_string(&path).expect("the file is readable");
            (name.to_string_lossy().into_owned(), text)
        })
        .collect()
}

#[test]
fn the_schemas_of_the_repository_are_up_to_date() {
    let written = folder("written", &[]);

    let output = run(&[CONTRACTS, &written]);

    assert!(output.status.success());
    assert_eq!(output.stdout, b"");
    assert!(
        files_in(&written) == files_in(SCHEMAS),
        "run `cargo run -- contracts schemas`"
    );
}

#[test]
fn a_contract_with_a_problem_writes_nothing() {
    let types = ("contracts/images/types/Image.yaml", "Image: Pixels\n");
    let header = ("contracts/images/contract.yaml", HEADER.1);
    let folder = folder("refused", &[header, types, ("schemas/images.json", "old")]);

    let refusal = refusal_of(&[&format!("{folder}/contracts"), &format!("{folder}/schemas")]);

    assert_eq!(refusal, "error: images: Image: there is no type `Pixels`\n");
    assert_eq!(files_in(&format!("{folder}/schemas"))["images.json"], "old");
}

#[test]
fn a_missing_folder_for_the_schemas_is_named() {
    let contracts = folder("nowhere", &[HEADER]);

    let refusal = refusal_of(&[&contracts, "missing"]);

    assert!(
        refusal.starts_with("error: missing/images.json: "),
        "{refusal}"
    );
}
