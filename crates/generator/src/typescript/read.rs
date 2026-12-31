//! The `index.js` of a package. It checks every value that TypeScript reads.

use crate::contract::Contract;
use crate::rust::{crate_of, package};

/// The part of `index.js` that is the same in every package.
const READER: &str = include_str!("../../templates/typescript/reader.js");

impl Contract {
    /// The `index.js` of the package. `schema.js` is next to it.
    #[must_use]
    pub fn typescript_reader(&self) -> String {
        let name = &self.name;
        let mut code = vec![
            format!("// Generated from contracts/{name}. Do not edit.\n"),
            r#"import { Ajv2020 } from "ajv/dist/2020.js";"#.to_owned(),
        ];
        let mut schemas = String::new();
        for other in self.uses.keys().map(|other| package(other)) {
            let own_name = crate_of(&other);
            code.push(format!(
                "import {{ schemas as {own_name} }} from {other:?};"
            ));
            schemas.extend(["...", &own_name, ", "]);
        }
        code.push("import schema from \"./schema.js\";\n".to_owned());
        code.push(format!("const FILE = \"{name}.json\";"));
        code.push(format!(
            "export const schemas = {{ {schemas}[FILE]: schema }};"
        ));
        code.push(format!("\n{READER}"));
        for name in self.type_names() {
            code.push(format!("export const read{name} = reader({name:?});"));
        }
        code.extend(self.typescript_api(false));
        code.push(String::new());
        code.join("\n")
    }
}
