//! The changelog of a release, from the messages of the commits.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::list::folder;

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../.github/changelog.sh");

/// The output of a command in the repository, without the settings of this computer.
fn run(root: &str, command: &str, arguments: &[&str]) -> String {
    let output = Command::new(command)
        .args(arguments)
        .current_dir(root)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .expect("the command starts");
    let refusal = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{command} {arguments:?}: {refusal}"
    );
    String::from_utf8(output.stdout).expect("stdout is UTF-8")
}

fn commit(root: &str, file: &str, message: &str) {
    let path = Path::new(root).join(file);
    fs::create_dir_all(path.parent().expect("a file is in a folder")).expect("it is writable");
    fs::write(path, message).expect("the folder is writable");
    run(root, "git", &["add", "."]);
    let author = ["-c", "user.name=a", "-c", "user.email=a@example.com"];
    run(
        root,
        "git",
        &[&author[..], &["commit", "-qm", message]].concat(),
    );
}

#[test]
fn a_release_lists_what_changed_in_its_contract() {
    let root = &folder("changelog", &[]);
    run(root, "git", &["init", "-q"]);
    let first =
        "feat: the contract `images`\n\nIt has the sizes\nof an image.\n\nAssisted By Dizge";
    commit(root, "contracts/images/contract.yaml", first);
    commit(root, "contracts/paint/contract.yaml", "feat: colors");
    run(root, "git", &["tag", "images-v0.0.1"]);
    run(root, "git", &["tag", "paint-v0.0.1"]);

    commit(
        root,
        "contracts/images/types/A.yaml",
        "docs: what a size is",
    );
    commit(
        root,
        "contracts/images/types/B.yaml",
        "fix: a width is never 0",
    );
    commit(
        root,
        "crates/contracts/images/src/lib.rs",
        "feat: the package",
    );
    let last = "feat: albums\n\n- An album has\n  a name.\n- It may be empty.\n\nCo-Authored-By: b";
    commit(root, "contracts/images/albums/types/Album.yaml", last);
    commit(root, "contracts/paint/types/A.yaml", "feat: shades");

    let now = run(root, SCRIPT, &["images"]);
    run(root, "git", &["tag", "images-v0.0.2"]);
    commit(root, "contracts/images/types/C.yaml", "feat: too late");

    let first = "### New\n\n- The contract `images`\n\n  It has the sizes of an image.\n\n";
    assert_eq!(run(root, SCRIPT, &["images", "images-v0.0.1"]), first);
    let second = "\
### New

- Albums

  - An album has a name.
  - It may be empty.

### Fixed

- A width is never 0

### Documentation

- What a size is

";
    assert_eq!(run(root, SCRIPT, &["images", "images-v0.0.2"]), second);
    assert_eq!(now, second);
}
