//! The codes of the lines that a package writes when it refuses JSON.

use std::collections::BTreeSet;
use std::path::Path;

use dizge_contracts_generator::{Choices, read_contracts};

const CONTRACTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../contracts");
const READER: &str = include_str!("../../templates/rust/read.rs");

/// Whoever answers a request or shows a mistake looks the codes up there.
#[test]
fn the_contract_lib_lists_every_code() {
    let contracts = read_contracts(Path::new(CONTRACTS)).expect("the contracts are fine");
    let codes = contracts["lib"].types["RuleCode"].choices.as_ref();
    let Choices(listed) = codes.expect("`RuleCode` is an enum");

    let written = READER.split('"').skip(1).step_by(2);
    let written = written.filter(|text| {
        let mut signs = text.chars();
        text.len() > 1 && signs.all(|sign| sign.is_ascii_uppercase() || sign == '_')
    });

    let listed: BTreeSet<_> = listed.keys().map(String::as_str).collect();
    assert_eq!(written.collect::<BTreeSet<_>>(), listed);
}
