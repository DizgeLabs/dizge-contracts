//! Checks the contracts in a folder, then lists them or generates code from them.

use std::error::Error;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use dizge_contracts_generator::{
    Choices, Contract, Contracts, Definition, Language, problems_of, read_contracts,
};

/// Every published package carries the license.
const LICENSE: &str = include_str!("../../../LICENSE");

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}

/// Lists the contracts, or generates code into the repository that a second folder names.
fn run() -> Result<(), Box<dyn Error>> {
    let mut folders = env::args().skip(1);
    let folder = folders
        .next()
        .ok_or("error: name the folder of the contracts")?;
    let contracts = read_contracts(Path::new(&folder))?;
    let problems = problems_of(&contracts);
    if !problems.is_empty() {
        return Err(problems.join("\n").into());
    }
    match folders.next() {
        Some(root) => generate(Path::new(&root), &contracts)?,
        None => list(&contracts)?,
    }
    Ok(())
}

fn generate(root: &Path, contracts: &Contracts) -> Result<(), String> {
    for contract in contracts.values() {
        let path = root.join(format!("schemas/{}.json", contract.name));
        let schema = format!("{:#}\n", contract.json_schema());
        write_file(&path, &schema)?;

        for language in &contract.languages {
            match language {
                Language::Rust => write_rust(root, contract, contracts, &schema)?,
                Language::TypeScript => write_typescript(root, contract, &schema)?,
            }
        }
    }
    Ok(())
}

fn write_rust(
    root: &Path,
    contract: &Contract,
    contracts: &Contracts,
    schema: &str,
) -> Result<(), String> {
    let package = root.join("crates/contracts").join(&contract.name);
    let sources = package.join("src");
    fs::create_dir_all(&sources).map_err(|error| refusal(&sources, &error))?;
    write_file(&sources.join("lib.rs"), &contract.rust_types())?;
    write_file(&sources.join("read.rs"), &contract.rust_reader())?;
    write_file(&sources.join("schema.json"), schema)?;
    if contract.publish {
        write_file(&package.join("README.md"), &contract.rust_readme())?;
        write_file(&package.join("LICENSE"), LICENSE)?;
    }
    write_file(
        &package.join("Cargo.toml"),
        &contract.rust_manifest(contracts),
    )
}

fn write_typescript(root: &Path, contract: &Contract, schema: &str) -> Result<(), String> {
    let package = root.join("packages").join(&contract.name);
    fs::create_dir_all(&package).map_err(|error| refusal(&package, &error))?;
    write_file(
        &package.join("package.json"),
        &contract.typescript_manifest(),
    )?;
    write_file(&package.join("index.d.ts"), &contract.typescript_types())?;
    write_file(&package.join("index.js"), &contract.typescript_reader())?;
    write_file(
        &package.join("schema.js"),
        &format!("export default {schema}"),
    )
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|error| refusal(path, &error))
}

fn refusal(path: &Path, error: &io::Error) -> String {
    format!("error: {}: {error}", path.display())
}

fn list(contracts: &Contracts) -> io::Result<()> {
    let mut output = io::stdout().lock();
    for contract in contracts.values() {
        write_summary(&mut output, contract)?;
    }
    Ok(())
}

fn write_summary(output: &mut impl Write, contract: &Contract) -> io::Result<()> {
    writeln!(output, "{} {}", contract.name, contract.version)?;
    for (other, types) in &contract.uses {
        writeln!(output, "  use {other}: {}", types.join(", "))?;
    }
    for (name, definition) in &contract.types {
        writeln!(output, "  type {name}: {}", summary_of(definition))?;
    }
    for (name, operation) in &contract.operations {
        let (http, returns) = (&operation.http, &operation.returns);
        writeln!(output, "  operation {name}: {http} -> {returns}")?;
    }
    for (name, event) in &contract.events {
        writeln!(output, "  event {name}: {}", event.data)?;
    }
    for (status, codes) in &contract.errors {
        writeln!(output, "  error {status}: {}", names_of(codes))?;
    }
    for (name, header) in &contract.headers {
        writeln!(output, "  header {name}: {}", header.type_ref)?;
    }
    Ok(())
}

fn summary_of(definition: &Definition) -> String {
    if let Some(type_ref) = &definition.type_ref {
        type_ref.to_string()
    } else if let Some(choices) = &definition.choices {
        names_of(choices)
    } else if let Some(names) = &definition.one_of {
        names.join(" | ")
    } else if definition.schema.is_some() {
        "JSON Schema".to_owned()
    } else {
        "object".to_owned()
    }
}

fn names_of(Choices(choices): &Choices) -> String {
    let names: Vec<_> = choices.keys().map(String::as_str).collect();
    names.join(", ")
}
