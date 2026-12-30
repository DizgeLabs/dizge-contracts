use std::error::Error;
use std::io::{self, Write};
use std::process::ExitCode;
use std::{env, fs};

use dizge_contracts_generator::definitions_of;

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
    let file = env::args().nth(1).ok_or("error: name a YAML file")?;
    let yaml = fs::read_to_string(&file).map_err(|error| format!("error: {file}: {error}"))?;

    let mut output = io::stdout().lock();
    for (name, definition) in definitions_of(&file, &yaml)? {
        writeln!(output, "{name}")?;
        for (name, field) in definition.fields {
            writeln!(output, "  {name}: {}", field.type_name)?;
        }
    }
    Ok(())
}
