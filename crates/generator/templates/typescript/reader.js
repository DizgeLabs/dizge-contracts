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
