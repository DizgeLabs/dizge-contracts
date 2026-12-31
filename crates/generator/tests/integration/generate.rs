//! The files that the program generates.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::list::{HEADER, folder, refusal_of, run};
use crate::sample::SAMPLE;

const REPOSITORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// The text of every file under the folder, by its path. The folder of a language that no contract
/// names does not exist.
pub fn files_in(folder: &Path) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let mut folders = Vec::new();
    if folder.exists() {
        folders.push(folder.to_owned());
    }
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(next).expect("the folder exists") {
            let path = entry.expect("the folder is readable").path();
            if path.is_dir() {
                // pnpm puts links to other packages there.
                if !path.ends_with("node_modules") {
                    folders.push(path);
                }
                continue;
            }
            let text = fs::read_to_string(&path).expect("the file is readable");
            let name = path.strip_prefix(folder).expect("the file is in it");
            files.insert(name.display().to_string(), text);
        }
    }
    files
}

/// A repository with no packages yet.
fn repository(name: &str) -> String {
    let root = folder(name, &[]);
    fs::create_dir(format!("{root}/schemas")).expect("the folder is writable");
    root
}

/// Generates the files of `root` again, somewhere else. `command` is what a developer runs then.
fn assert_up_to_date(name: &str, root: &str, command: &str) {
    let old = Path::new(root);
    let root = repository(name);

    let output = run(&[&format!("{}/contracts", old.display()), &root]);

    assert!(output.status.success());
    assert_eq!(output.stdout, b"");
    for folder in ["schemas", "crates/contracts", "packages"] {
        let written = files_in(&Path::new(&root).join(folder));
        let mut files = files_in(&old.join(folder));
        files.retain(|name, _| !name.contains("/tests/") && name != ".gitkeep");

        let names: Vec<_> = files.keys().collect();
        assert_eq!(written.keys().collect::<Vec<_>>(), names, "in {folder}");
        for (name, text) in written {
            let old = format!("{folder}/{name} is old, run `{command}`");
            assert!(files[&name] == text, "{old}");
        }
    }
}

#[test]
fn the_generated_files_are_up_to_date() {
    assert_up_to_date("written", REPOSITORY, "cargo run -- contracts .");
}

#[test]
fn the_generated_files_of_the_sample_are_up_to_date() {
    let sample = "crates/generator/tests/sample";
    let command = format!("cargo run -- {sample}/contracts {sample}");
    assert_up_to_date("written-sample", SAMPLE, &command);
}

#[test]
fn a_contract_with_a_problem_writes_nothing() {
    let root = repository("refused");
    let types = ("images/types/Image.yaml", "Image: Pixels\n");
    let contracts = folder("refused-contracts", &[HEADER, types]);

    let refusal = refusal_of(&[&contracts, &root]);

    assert_eq!(refusal, "error: images: Image: there is no type `Pixels`\n");
    assert!(files_in(Path::new(&root)).is_empty());
}

#[test]
fn a_folder_that_is_not_a_repository_stays_empty() {
    let root = folder("nowhere", &[]);
    let contracts = folder("nowhere-contracts", &[HEADER]);

    let refusal = refusal_of(&[&contracts, &root]);

    let expected = format!("error: {root}/schemas/images.json: ");
    assert!(refusal.starts_with(&expected), "{refusal}");
    assert!(!Path::new(&root).join("crates").exists());
}

#[test]
fn only_a_package_for_crates_io_has_a_readme_and_the_license() {
    for (publish, expected) in [("", true), ("publish: false\n", false)] {
        let root = repository("publish");
        let header = format!("{}{publish}", HEADER.1);
        let contracts = folder("publish-contracts", &[("images/contract.yaml", &header)]);

        let output = run(&[&contracts, &root]);

        assert!(output.status.success());
        let package = Path::new(&root).join("crates/contracts/images");
        let written = ["README.md", "LICENSE"].map(|file| package.join(file).exists());
        assert_eq!(written, [expected; 2], "{publish}");
    }
}

#[test]
fn a_contract_has_a_package_for_each_of_its_languages() {
    let packages = [
        "crates/contracts/images/Cargo.toml",
        "packages/images/package.json",
    ];
    for (languages, expected) in [
        ("rust", [true, false]),
        ("typescript", [false, true]),
        ("rust, typescript", [true, true]),
    ] {
        let root = repository("languages");
        let header = format!("contract: images\nversion: 1.0.0\nlanguages: [{languages}]\n");
        let contracts = folder("languages-contracts", &[("images/contract.yaml", &header)]);

        let output = run(&[&contracts, &root]);

        assert!(output.status.success());
        let written = packages.map(|file| Path::new(&root).join(file).exists());
        assert_eq!(written, expected, "{languages}");
    }
}
