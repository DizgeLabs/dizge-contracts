//! What the program prints for a file.

use std::fs;
use std::process::{Command, Output};

const CONTRACTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../contracts");

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dizge-contracts-generator"))
        .args(arguments)
        .output()
        .expect("the program starts")
}

/// Fails unless the program ended with an error and wrote nothing to stdout.
fn refusal_of(arguments: &[&str]) -> String {
    let output = run(arguments);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    String::from_utf8(output.stderr).expect("stderr is UTF-8")
}

fn listing_of(file: &str) -> String {
    let output = run(&[&format!("{CONTRACTS}/{file}")]);

    assert!(output.status.success());
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}

#[test]
fn a_file_is_listed_with_its_types_and_fields() {
    assert_eq!(
        listing_of("text-search/types/SortOrder.yaml"),
        "\
SortOrder: object
  field: SearchPath
  dir: asc, desc
  agg?: SortBy | null
SortBy: min, max, sum, avg, count
SearchName: string
SearchField: string
"
    );
}

#[test]
fn a_type_written_as_json_schema_is_listed() {
    let listing = listing_of("text-search/types/SearchFilter.yaml");

    assert!(listing.ends_with("SearchValue: JSON Schema\n"), "{listing}");
}

#[test]
fn every_type_file_of_the_contracts_is_listed() {
    let mut files = Vec::new();
    for contract in fs::read_dir(CONTRACTS).expect("the folder exists") {
        let types = contract
            .expect("the folder is readable")
            .path()
            .join("types");
        for file in fs::read_dir(types).expect("a contract has types") {
            files.push(file.expect("the folder is readable").path());
        }
    }
    let arguments: Vec<_> = files.iter().filter_map(|file| file.to_str()).collect();

    let output = run(&arguments);

    let refusal = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{refusal}");

    let listing = String::from_utf8_lossy(&output.stdout);
    for file in files.iter().filter_map(|file| file.file_stem()?.to_str()) {
        let object = format!("{file}: object\n");
        assert!(file == "shared" || listing.contains(&object), "{file}");
    }
}

#[test]
fn a_mistake_is_shown_with_the_name_of_its_file() {
    let file = concat!(env!("CARGO_TARGET_TMPDIR"), "/mistake.yaml");
    fs::write(file, "PageParams:\n  feilds: {}\n").expect("the folder is writable");

    let refusal = refusal_of(&[file]);

    assert!(refusal.contains(&format!("{file}:2:3")), "{refusal}");
}

#[test]
fn a_missing_file_is_named() {
    let refusal = refusal_of(&["nowhere.yaml"]);

    assert!(refusal.starts_with("error: nowhere.yaml: "), "{refusal}");
}

#[test]
fn a_call_without_a_file_says_what_is_missing() {
    assert_eq!(refusal_of(&[]), "error: name a YAML file\n");
}
