//! The pages show YAML that works, and their links lead somewhere.

use std::fs;
use std::path::{Path, PathBuf};

use crate::generate::files_in;
use crate::sample::SAMPLE;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn pages() -> Vec<(PathBuf, String)> {
    let root = Path::new(ROOT);
    let docs = files_in(&root.join("docs")).into_keys();
    let docs = docs.map(|name| root.join("docs").join(name));
    let pages = docs.chain([root.join("README.md"), root.join("AGENTS.md")]);
    pages
        .map(|page| {
            let text = fs::read_to_string(&page).expect("the page is readable");
            (page, text)
        })
        .collect()
}

/// The code blocks of a page in one language.
fn blocks<'a>(text: &'a str, language: &str) -> Vec<&'a str> {
    let start = format!("```{language}\n");
    let blocks = text.split(&start).skip(1);
    blocks
        .map(|block| block.split("```").next().expect("a block has text"))
        .collect()
}

/// The part of a link that names a heading.
fn anchor(heading: &str) -> String {
    let heading = heading.trim_start_matches('#').trim().to_lowercase();
    let kept = heading
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_".contains(*c));
    kept.collect::<String>().replace(' ', "-")
}

#[test]
fn the_yaml_of_the_pages_is_in_the_sample() {
    let files = files_in(&Path::new(SAMPLE).join("contracts"));
    let files: Vec<_> = files
        .values()
        .map(|text| text.replace("sample-", ""))
        .collect();
    let mut found = 0;

    for (page, text) in pages() {
        for block in blocks(&text, "yaml") {
            let known = files.iter().any(|file| file.contains(block));
            assert!(
                known,
                "{}: no file of the sample has\n{block}",
                page.display()
            );
            found += 1;
        }
    }
    assert!(found > 10, "only {found} blocks");
}

#[test]
fn the_links_of_the_pages_lead_somewhere() {
    for (page, text) in pages() {
        // Every second part is a code block.
        let prose: String = text.split("```").step_by(2).collect();
        for link in prose.split("](").skip(1) {
            let link = link.split(')').next().expect("a link has text");
            if link.starts_with("https://") {
                continue;
            }
            let (file, heading) = link.split_once('#').unwrap_or((link, ""));
            let target = match file {
                "" => page.clone(),
                file => page.parent().expect("a page is in a folder").join(file),
            };
            let place = format!("{}: {link}", page.display());
            let target = fs::read_to_string(&target).unwrap_or_else(|_| panic!("{place}"));
            let mut headings = target.lines().filter(|line| line.starts_with('#'));
            assert!(
                heading.is_empty() || headings.any(|line| anchor(line) == heading),
                "{place}"
            );
        }
    }
}
