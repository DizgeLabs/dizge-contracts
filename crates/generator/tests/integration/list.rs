//! What the program prints for a file.

use std::fs;
use std::process::{Command, Output};

const PAGE_PARAMS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../contracts/images/types/PageParams.yaml"
);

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

#[test]
fn a_file_is_listed_with_its_types_and_fields() {
    let output = run(&[PAGE_PARAMS]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        "PageParams\n  page?: integer\n  size?: integer\n"
    );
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
