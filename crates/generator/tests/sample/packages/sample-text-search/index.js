// Generated from contracts/sample-text-search. Do not edit.

import { Ajv2020 } from "ajv/dist/2020.js";
import schema from "./schema.js";

const FILE = "sample-text-search.json";
export const schemas = { [FILE]: schema };

const ajv = new Ajv2020({
    allErrors: true,
    // Every object of JavaScript has a `constructor`, also when the JSON has none.
    ownProperties: true,
    strictTypes: false,
    verbose: true,
});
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
        // "if" only repeats that the schema in its "then" or "else" was broken.
        const errors = validate.errors.filter(({ keyword }) => keyword !== "if");
        throw new Error(errors.map(problem).join("\n"));
    };
}

function problem({ instancePath, keyword, message, params, parentSchema }) {
    if (keyword === "false schema") {
        // The rule `absent` of a `when` table. ajv says "boolean schema is false".
        return `${instancePath}: must be absent`;
    }
    // A missing field has no value to look at, so its schema says what is allowed.
    const missing = parentSchema.properties?.[params.missingProperty];
    const values = params.allowedValues ?? missing?.enum;
    const value = params.additionalProperty ?? params.allowedValue ?? missing?.const;
    const detail = values?.join(", ") ?? value;
    return `${instancePath || "/"}: ${message}${detail ? `: ${detail}` : ""}`;
}

export const readSearchRequest = reader("SearchRequest");
export const readSearchOrder = reader("SearchOrder");
export const readSearchText = reader("SearchText");
