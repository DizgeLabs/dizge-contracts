use std::error::Error;
use std::io::{self, Write};
use std::process::ExitCode;
use std::{env, fs};

use dizge_contracts_generator::{Choices, Definition, definitions_of};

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
    let files: Vec<String> = env::args().skip(1).collect();
    if files.is_empty() {
        return Err("error: name a YAML file".into());
    }

    let mut output = io::stdout().lock();
    for file in files {
        let yaml = fs::read_to_string(&file).map_err(|error| format!("error: {file}: {error}"))?;
        for (name, definition) in definitions_of(&file, &yaml)? {
            writeln!(output, "{name}: {}", summary_of(&definition))?;
            for (name, field) in definition.fields.iter().flatten() {
                writeln!(output, "  {name}: {}", summary_of(field))?;
            }
        }
    }

    Ok(())
}

fn summary_of(definition: &Definition) -> String {
    if let Some(type_ref) = &definition.type_ref {
        type_ref.to_string()
    } else if let Some(Choices(choices)) = &definition.choices {
        let values: Vec<_> = choices.keys().map(String::as_str).collect();
        values.join(", ")
    } else if definition.schema.is_some() {
        "JSON Schema".to_owned()
    } else {
        "object".to_owned()
    }
}
