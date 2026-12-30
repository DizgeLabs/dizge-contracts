//! Checks the contracts in a folder and lists what they hold.

use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use dizge_contracts_generator::{Choices, Contract, Definition, problems_of, read_contracts};

fn main() -> ExitCode {
    match list() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::FAILURE
        }
    }
}
fn list() -> Result<(), Box<dyn Error>> {
    let folder = env::args()
        .nth(1)
        .ok_or("error: name the folder of the contracts")?;
    let contracts = read_contracts(Path::new(&folder))?;
    let problems = problems_of(&contracts);
    if !problems.is_empty() {
        return Err(problems.join("\n").into());
    }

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
    Ok(())
}

fn summary_of(definition: &Definition) -> String {
    if let Some(type_ref) = &definition.type_ref {
        type_ref.to_string()
    } else if let Some(choices) = &definition.choices {
        names_of(choices)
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
