//! Generated from contracts/lib. Do not edit.
//! Reads each type, then checks it with its JSON Schema.

#![allow(non_camel_case_types, non_snake_case, unused)]

use std::collections::BTreeMap;
use std::sync::LazyLock;

use jsonschema::{Registry, Validator};
use serde::de::{Error, Visitor};
use serde::{Deserialize, Deserializer, Serialize, forward_to_deserialize_any};
use serde_json::{Value, json};

use super::*;

// The patterns that the generator writes itself, as in its `schema.rs`.
const UUID: &str = "^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$";
/// At most microseconds, and always a time zone.
const TIMESTAMP: &str = r"^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]{1,6})?(Z|[+-]([01][0-9]|2[0-3]):[0-5][0-9])$";
/// One character that is not white space. `\S` differs between languages.
const NOT_BLANK: &str =
    r"[^\u0009-\u000d\u001c-\u0020\u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]";

static SCHEMAS: LazyLock<BTreeMap<&str, Value>> = LazyLock::new(|| {
    let schemas = schemas().into_iter();
    let schemas = schemas.map(|(file, text)| (file, serde_json::from_str(text)));
    let schemas = schemas.map(|(file, schema)| (file, schema.expect("the schema is JSON")));
    schemas.collect()
});

static REGISTRY: LazyLock<Registry> = LazyLock::new(|| {
    let schemas = SCHEMAS.iter();
    let schemas = schemas.map(|(file, schema)| (format!("json-schema:///{file}"), schema.clone()));
    let registry = Registry::new().extend(schemas);
    let registry = registry.and_then(|registry| registry.prepare());
    registry.expect("the schemas are valid")
});

/// One for each type. It is made when the type is checked for the first time.
static VALIDATORS: LazyLock<BTreeMap<&str, std::sync::OnceLock<Validator>>> = LazyLock::new(|| {
    let types = SCHEMAS[FILE]["$defs"].as_object().into_iter().flatten();
    let types = types.map(|(name, _)| (name.as_str(), std::sync::OnceLock::new()));
    types.collect()
});

fn validator(name: &str) -> &'static Validator {
    VALIDATORS[name].get_or_init(|| {
        let place = format!("json-schema:///{FILE}#/$defs/{name}");
        let options = jsonschema::options().with_registry(&REGISTRY);
        let validator = options.build(&json!({ "$ref": place }));
        validator.expect("the schema is valid")
    })
}

/// Writes a line for each mistake: where it is, a code for programs and a sentence for people. The value
/// is not in it, because it may be long or a secret.
fn check(name: &str, record: &impl Serialize) -> Result<(), String> {
    use std::collections::HashSet;

    // Code can fill a type with something that JSON cannot have, such as the same field twice.
    let record = serde_json::to_value(record);
    let record = record.map_err(|error| format!(": NOT_VALID: {error}"))?;
    let mut problems = Vec::new();
    for error in validator(name).iter_errors(&record) {
        let (schema, because) = broken(name, &error);
        let keyword = error.kind().keyword();
        for place in places(&error) {
            problems.push((place, because, explain(keyword, schema)));
        }
    }

    // A rule of `when` repeats what the field itself asks for. That is said once, without the `when`.
    let own = problems.iter().filter(|(_, because, _)| because.is_none());
    let own: HashSet<_> = own.map(|(place, ..)| place.clone()).collect();
    problems.retain(|(place, because, _)| because.is_none() || !own.contains(place));

    let mut lines = Vec::new();
    let mut written = HashSet::new();
    for (place, because, (code, text)) in problems {
        let line = match because {
            None => format!("{place}: {code}: {text}"),
            Some(field) if code == "MISSING" => {
                format!("{place}: {code}: {text}, because of `{field}`")
            }
            Some(field) => format!("{place}: DOES_NOT_FIT: {text}, because of `{field}`"),
        };
        if written.insert(line.clone()) {
            lines.push(line);
        }
    }
    if lines.is_empty() {
        return Ok(());
    }
    Err(lines.join("\n"))
}

/// Adds the mistakes in the fields that are checked on their own, with the place of the field in front.
fn with_fields(
    own: Result<(), String>,
    fields: &[(&str, Result<(), String>)],
) -> Result<(), String> {
    let mut lines = Vec::from_iter(own.err());
    for (place, found) in fields {
        let found = found.as_ref().err().into_iter();
        let found = found.flat_map(|found| found.lines());
        lines.extend(found.map(|line| format!("{place}{line}")));
    }
    if lines.is_empty() {
        return Ok(());
    }
    Err(lines.join("\n"))
}

/// Where the mistakes are. A field that is missing or unknown has a place too.
fn places(error: &jsonschema::ValidationError) -> Vec<String> {
    use jsonschema::error::ValidationErrorKind::{AdditionalProperties, Required};

    let object = error.instance_path();
    let places = match error.kind() {
        Required { property } => {
            vec![object.join(property.as_str().unwrap_or_default())]
        }
        AdditionalProperties { unexpected } => {
            let fields = unexpected.iter();
            fields.map(|field| object.join(field.as_str())).collect()
        }
        _ => vec![object.clone()],
    };
    // The name of an unknown field comes from outside. It may not begin a new line or be very long.
    let tidy = places.iter().map(|place| {
        let place = place.as_str().chars().take(200);
        let place = place.map(|sign| if sign.is_control() { '?' } else { sign });
        place.collect::<String>().replace(": ", "? ")
    });
    tidy.collect()
}

/// The schema with the broken keyword, and the field of a `when` table that asks for it. Null when the
/// schema is not found.
fn broken(
    name: &str,
    error: &jsonschema::ValidationError,
) -> (&'static Value, Option<&'static str>) {
    let mut file = FILE;
    let mut schema = &SCHEMAS[file]["$defs"][name];
    let mut because = None;
    // The first step leads from the validator to the type, and the last one to the keyword.
    let path = error.evaluation_path().as_str();
    let steps: Vec<_> = path.split('/').skip(2).collect();
    for step in &steps[..steps.len().saturating_sub(1)] {
        if *step == "then" && schema["then"]["$ref"].is_null() {
            let fields = schema["if"]["properties"].as_object();
            because = fields.and_then(|fields| fields.keys().next().map(String::as_str));
        }
        let target = schema["$ref"].as_str().and_then(|it| it.split_once('#'));
        let next = match target {
            Some((other, place)) if *step == "$ref" => {
                if !other.is_empty() {
                    file = other;
                }
                SCHEMAS.get(file).and_then(|whole| whole.pointer(place))
            }
            _ => schema.pointer(&format!("/{step}")),
        };
        schema = next.unwrap_or(&Value::Null);
    }
    (schema, because)
}

/// A code for programs, and a sentence for people.
fn explain(keyword: &str, schema: &Value) -> (&'static str, String) {
    let limit = &schema[keyword];
    let plain = |value: &Value| value.as_str().map_or(value.to_string(), str::to_owned);
    let count = |one: &str, many: &str| format!("{limit} {}", if limit == 1 { one } else { many });
    match keyword {
        _ if schema.is_null() => ("NOT_VALID", "breaks a rule of the contract".to_owned()),
        "required" => ("MISSING", "is required".to_owned()),
        "additionalProperties" => ("UNKNOWN_FIELD", "is not in the contract".to_owned()),
        "type" => ("WRONG_TYPE", format!("has to be {}", kind(limit))),
        "const" => ("UNKNOWN_VALUE", format!("has to be {}", plain(limit))),
        "enum" => {
            let values = limit.as_array().into_iter().flatten().map(plain);
            let values = values.collect::<Vec<_>>().join(", ");
            ("UNKNOWN_VALUE", format!("has to be one of: {values}"))
        }
        "pattern" if limit == NOT_BLANK => ("NOT_BLANK", "may not be blank".to_owned()),
        "pattern" if limit == UUID => ("WRONG_FORM", "is not a uuid".to_owned()),
        "pattern" if limit == TIMESTAMP => ("WRONG_FORM", "is not a timestamp".to_owned()),
        "pattern" => {
            // The `form` is alone with its pattern. Next to anything else, the description is a `doc`.
            let alone = schema.as_object().is_some_and(|keys| keys.len() == 2);
            let form = schema["description"].as_str().filter(|_| alone);
            let form = form.map_or(String::new(), |form| format!(": {form}"));
            ("WRONG_FORM", format!("has the wrong form{form}"))
        }
        "minLength" => {
            let least = count("character", "characters");
            ("TOO_SHORT", format!("needs at least {least}"))
        }
        "maxLength" => {
            let most = count("character", "characters");
            ("TOO_LONG", format!("may have at most {most}"))
        }
        "minItems" => {
            let least = count("entry", "entries");
            ("TOO_FEW", format!("needs at least {least}"))
        }
        "maxItems" => {
            let most = count("entry", "entries");
            ("TOO_MANY", format!("may have at most {most}"))
        }
        "uniqueItems" => ("NOT_UNIQUE", "has an entry twice".to_owned()),
        "minimum" => ("TOO_SMALL", format!("may not be less than {limit}")),
        "maximum" => ("TOO_LARGE", format!("may not be more than {limit}")),
        "falseSchema" => ("DOES_NOT_FIT", "has to be left out".to_owned()),
        _ => match limit["required"].as_array().map(Vec::as_slice) {
            Some([Value::String(first), Value::String(second)]) if keyword == "not" => {
                let text = format!("only one of `{first}` and `{second}` may have a value");
                ("DOES_NOT_FIT", text)
            }
            _ => ("NOT_VALID", "breaks a rule of the contract".to_owned()),
        },
    }
}

/// A type of JSON Schema in words.
fn kind(name: &Value) -> String {
    let word = |name: &Value| match name.as_str().unwrap_or_default() {
        "string" => "a text",
        "integer" => "a whole number",
        "number" => "a number",
        "boolean" => "true or false",
        "array" => "a list",
        "object" => "an object",
        _ => "null",
    };
    match name.as_array() {
        Some(names) => names.iter().map(word).collect::<Vec<_>>().join(" or "),
        None => word(name).to_owned(),
    }
}

/// Reads any JSON and checks it, before its type is known.
fn checked_json<'de, D: Deserializer<'de>>(deserializer: D, name: &str) -> Result<Value, D::Error> {
    let record = Value::deserialize(deserializer)?;
    check(name, &record).map_err(D::Error::custom)?;
    Ok(record)
}

/// Reads an optional field that is there, so `null` is only fine when its type allows it.
fn present<'de, T, D>(deserializer: D) -> Result<Option<T>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// Serde also reads an object from a list of its values. This refuses the list.
struct Object<D>(D);

impl<'de, D: Deserializer<'de>> Deserializer<'de> for Object<D> {
    type Error = D::Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, D::Error> {
        self.0.deserialize_map(visitor)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes byte_buf option unit
        unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any
    }
}

/// Serde also reads the value of an enum from an object, such as `{ "done": null }`. This takes a text.
macro_rules! text {
    ($type:ident: $($value:literal => $variant:ident,)+) => {
        impl $type {
            /// The value as it is in the JSON.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value,)+
                }
            }
        }

        /// Rust has no other values than those of the contract.
        impl Checked for $type {
            fn check(&self) -> Result<(), String> {
                Ok(())
            }
        }

        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                match String::deserialize(deserializer)?.as_str() {
                    $($value => Ok(Self::$variant),)+
                    other => Err(D::Error::unknown_variant(other, &[$($value),+])),
                }
            }
        }
    };
}

/// Writes the unknown fields of an open type. With the name of a known one, the JSON would have it twice.
macro_rules! rest {
    ($write:ident $($name:literal)*) => {
        pub(super) fn $write<S: serde::Serializer>(
            rest: &serde_json::Map<String, Value>,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            let names: &[&str] = &[$($name),*];
            if let Some(name) = names.iter().find(|name| rest.contains_key(**name)) {
                let problem = format!("`{name}` is in `rest`, but the contract names it");
                return Err(serde::ser::Error::custom(problem));
            }
            rest.serialize(serializer)
        }
    };
}

/// The JSON that serde writes from a value has all that the schema asks for, also the tag.
macro_rules! by_schema {
    ($type:ident) => {
        impl Checked for $type {
            fn check(&self) -> Result<(), String> {
                check(stringify!($type), self)
            }
        }
    };
}

macro_rules! checked {
    ($type:ident $fields:ident) => {
        by_schema! { $type }

        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let record = $fields::deserialize(Object(deserializer))?;
                check(stringify!($type), &record).map_err(D::Error::custom)?;
                Ok(record)
            }
        }
    };
}

/// The struct does not have the tag, so the tag is checked and taken out before serde fills it.
macro_rules! tagged {
    ($type:ident $fields:ident $tag:literal) => {
        by_schema! { $type }

        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let mut record = checked_json(deserializer, stringify!($type))?;
                if let Value::Object(fields) = &mut record {
                    fields.remove($tag);
                }
                $fields::deserialize(record).map_err(D::Error::custom)
            }
        }
    };
}

/// The contract has no rule for what is around the `T`, so serde alone reads it. The fields that are named
/// have rules of their own.
macro_rules! plain {
    ($type:ident<$of:ident> $fields:ident $($place:literal $field:ident)*) => {
        impl<$of: Checked> Checked for $type<$of> {
            fn check(&self) -> Result<(), String> {
                with_fields(Ok(()), &[$(($place, self.$field.check())),*])
            }
        }

        impl<'de, $of: Deserialize<'de>> Deserialize<'de> for $type<$of> {
            fn deserialize<__D: Deserializer<'de>>(deserializer: __D) -> Result<Self, __D::Error> {
                $fields::deserialize(Object(deserializer))
            }
        }
    };
}

/// The schema checks everything around the `T`. The type that the code chose reads and checks the `T`
/// itself, in the fields that are named.
macro_rules! generic {
    ($type:ident<$of:ident> $fields:ident $($place:literal $field:ident)*) => {
        impl<$of: Serialize + Checked> Checked for $type<$of> {
            fn check(&self) -> Result<(), String> {
                let own = check(stringify!($type), self);
                with_fields(own, &[$(($place, self.$field.check())),*])
            }
        }

        impl<'de, $of: Deserialize<'de>> Deserialize<'de> for $type<$of> {
            fn deserialize<__D: Deserializer<'de>>(deserializer: __D) -> Result<Self, __D::Error> {
                let record = checked_json(deserializer, stringify!($type))?;
                $fields::deserialize(record).map_err(__D::Error::custom)
            }
        }
    };
}

/// Reads the type that the tag names.
macro_rules! one_of {
    ($type:ident $tag:literal: $($value:pat => $variant:ident,)+) => {
        by_schema! { $type }

        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let record = checked_json(deserializer, stringify!($type))?;
                match record.get($tag).and_then(Value::as_str) {
                    $($value => {
                        let record = $variant::deserialize(record).map_err(D::Error::custom)?;
                        Ok($type::$variant(record))
                    })+
                    _ => Err(D::Error::custom("the schema has another tag")),
                }
            }
        }
    };
}

const FILE: &str = "lib.json";

/// The JSON Schema of this contract and of each one it uses, by file name.
pub fn schemas() -> BTreeMap<&'static str, &'static str> {
    let mut schemas = BTreeMap::from([(FILE, include_str!("schema.json"))]);
    schemas
}

#[derive(Deserialize)]
#[serde(remote = "CheckReport", deny_unknown_fields)]
struct CheckReport_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub name: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub scope: HealthScope,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub required: bool,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub status: HealthStatus,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub description: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "durationMs")]
    pub duration_ms: i64,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub data: Option<serde_json::Map<String, serde_json::Value>>,
}
checked! { CheckReport CheckReport_ }

text! {
    HealthScope:
    "process" => Process,
    "instance" => Instance,
    "shared" => Shared,
}

#[derive(Deserialize)]
#[serde(remote = "HealthReport", deny_unknown_fields)]
struct HealthReport_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub status: HealthStatus,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub service: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub version: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub commit: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub environment: HealthReportEnvironment,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "instanceId")]
    pub instance_id: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub timestamp: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "totalDurationMs")]
    pub total_duration_ms: i64,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub checks: Vec<CheckReport>,
}
checked! { HealthReport HealthReport_ }

text! {
    HealthReportEnvironment:
    "development" => Development,
    "test" => Test,
    "staging" => Staging,
    "production" => Production,
}

text! {
    HealthStatus:
    "healthy" => Healthy,
    "degraded" => Degraded,
    "unhealthy" => Unhealthy,
}

#[derive(Deserialize)]
#[serde(remote = "DataResponse", deny_unknown_fields)]
#[serde(bound = "T: Deserialize<'de>")]
struct DataResponse_<T> {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub data: T,
}
plain! { DataResponse<T> DataResponse_ "/data" data }

#[derive(Deserialize)]
#[serde(remote = "ErrorResponse")]
struct ErrorResponse_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub title: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub status: i64,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub detail: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub code: Code,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub context: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}
rest! { rest_of_ErrorResponse "title" "status" "detail" "code" "context" }
checked! { ErrorResponse ErrorResponse_ }

#[derive(Deserialize)]
#[serde(remote = "PagedResponse", deny_unknown_fields)]
#[serde(bound = "T: Deserialize<'de>")]
struct PagedResponse_<T> {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub data: Vec<T>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub page: PageInfo,
}
plain! { PagedResponse<T> PagedResponse_ "/data" data "/page" page }

#[derive(Deserialize)]
#[serde(remote = "PageInfo", deny_unknown_fields)]
struct PageInfo_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub number: i64,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub size: i64,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub total: i64,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "totalPages")]
    pub total_pages: i64,
}
checked! { PageInfo PageInfo_ }

text! {
    RuleCode:
    "MISSING" => Missing,
    "UNKNOWN_FIELD" => UnknownField,
    "WRONG_TYPE" => WrongType,
    "UNKNOWN_VALUE" => UnknownValue,
    "NOT_BLANK" => NotBlank,
    "TOO_SHORT" => TooShort,
    "TOO_LONG" => TooLong,
    "WRONG_FORM" => WrongForm,
    "TOO_SMALL" => TooSmall,
    "TOO_LARGE" => TooLarge,
    "TOO_FEW" => TooFew,
    "TOO_MANY" => TooMany,
    "NOT_UNIQUE" => NotUnique,
    "DOES_NOT_FIT" => DoesNotFit,
    "NOT_VALID" => NotValid,
}

#[derive(Deserialize)]
#[serde(remote = "ValidationFailure", deny_unknown_fields)]
struct ValidationFailure_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "fieldErrors")]
    pub field_errors: Vec<FieldError>,
}
checked! { ValidationFailure ValidationFailure_ }

#[derive(Deserialize)]
#[serde(remote = "FieldError", deny_unknown_fields)]
struct FieldError_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub field: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub code: Option<Code>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub message: String,
}
checked! { FieldError FieldError_ }
