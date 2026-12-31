//! The `index.js` of a package. It checks every value that TypeScript reads.

use crate::contract::Contract;
use crate::rust::{crate_of, package};

/// The part of `index.js` that is the same in every package.
const READER: &str = r#"
const ajv = new Ajv2020({ allErrors: true, strictTypes: false });
for (const [file, schema] of Object.entries(schemas)) {
    ajv.addSchema(schema, file);
}

function reader(name) {
    let validate;
    return (value) => {
        validate ??= ajv.compile({ $ref: `${FILE}#/$defs/${name}` });
        if (validate(value)) {
            return value;
        }
        // "if" only repeats that a rule of a `when` table was broken.
        const errors = validate.errors.filter(({ keyword }) => keyword !== "if");
        throw new Error(errors.map(problem).join("\n"));
    };
}

function problem({ instancePath, message, params }) {
    const detail = params.additionalProperty ?? params.allowedValues?.join(", ");
    return `${instancePath || "/"}: ${message}${detail ? `: ${detail}` : ""}`;
}
"#;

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
        code.push(READER.to_owned());
        for name in self.type_names() {
            code.push(format!("export const read{name} = reader({name:?});"));
        }
        code.extend(self.typescript_api(false));
        code.push(String::new());
        code.join("\n")
    }
}
