//! The files that the program generates.

use std::collections::BTreeMap;
use std::fs;

use crate::list::{CONTRACTS, HEADER, folder, refusal_of, run};

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const FOLDERS: [&str; 2] = ["schemas", "crates/contracts/src"];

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

/// A repository with every folder that the program writes to, and nothing in them.
fn repository(name: &str) -> String {
    let root = folder(name, &[]);
    for folder in FOLDERS {
        fs::create_dir_all(format!("{root}/{folder}")).expect("the folder is writable");
    }
    root
}

#[test]
fn the_generated_files_are_up_to_date() {
    let written = repository("written");

    let output = run(&[CONTRACTS, &written]);

    assert!(output.status.success());
    assert_eq!(output.stdout, b"");
    for folder in FOLDERS {
        let mut files = files_in(&format!("{REPOSITORY}/{folder}"));
        files.remove("lib.rs");
        assert!(
            files_in(&format!("{written}/{folder}")) == files,
            "{folder} is old, run `cargo run -- contracts .`"
        );
    }
}

#[test]
fn each_contract_is_a_module_of_the_crate() {
    let mut files = files_in(&format!("{REPOSITORY}/crates/contracts/src"));
    let lib = files.remove("lib.rs").expect("the crate has a lib.rs");

    for file in files.keys() {
        let module = format!("pub mod {};", file.trim_end_matches(".rs"));
        assert!(
            lib.contains(&module),
            "add `{module}` to crates/contracts/src/lib.rs"
        );
    }
}

#[test]
fn a_contract_with_a_problem_writes_nothing() {
    let root = repository("refused");
    let types = ("images/types/Image.yaml", "Image: Pixels\n");
    let contracts = folder("refused-contracts", &[HEADER, types]);

    let refusal = refusal_of(&[&contracts, &root]);

    assert_eq!(refusal, "error: images: Image: there is no type `Pixels`\n");
    for folder in FOLDERS {
        assert!(files_in(&format!("{root}/{folder}")).is_empty(), "{folder}");
    }
}

#[test]
fn a_folder_that_is_missing_is_named() {
    let contracts = folder("nowhere", &[HEADER]);

    let refusal = refusal_of(&[&contracts, "missing"]);

    assert!(
        refusal.starts_with("error: missing/schemas/images.json: "),
        "{refusal}"
    );
}
