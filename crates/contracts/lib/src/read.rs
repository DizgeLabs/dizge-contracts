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

static SCHEMAS: LazyLock<Registry> = LazyLock::new(|| {
    let schemas = schemas().into_iter().map(|(file, text)| {
        let schema: Value = serde_json::from_str(text).expect("the schema is JSON");
        (format!("json-schema:///{file}"), schema)
    });
    let registry = Registry::new().extend(schemas);
    let registry = registry.and_then(|registry| registry.prepare());
    registry.expect("the schemas are valid")
});

fn validator(name: &str) -> Validator {
    let place = format!("json-schema:///{FILE}#/$defs/{name}");
    let options = jsonschema::options().with_registry(&SCHEMAS);
    let validator = options.build(&json!({ "$ref": place }));
    validator.expect("the schema is valid")
}

fn check(validator: &Validator, record: &impl Serialize) -> Result<(), String> {
    let record = serde_json::to_value(record).map_err(|error| error.to_string())?;
    let problems = validator.iter_errors(&record);
    let problems: Vec<_> = problems
        .map(|problem| format!("{}: {problem}", problem.instance_path()))
        .collect();
    if problems.is_empty() {
        return Ok(());
    }
    Err(problems.join("\n"))
}

/// Reads any JSON and checks it, before its type is known.
fn checked_json<'de, D: Deserializer<'de>>(
    deserializer: D,
    validator: &Validator,
) -> Result<Value, D::Error> {
    let record = Value::deserialize(deserializer)?;
    check(validator, &record).map_err(D::Error::custom)?;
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

macro_rules! checked {
    ($type:ident $fields:ident) => {
        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                static VALIDATOR: LazyLock<Validator> =
                    LazyLock::new(|| validator(stringify!($type)));
                let record = $fields::deserialize(Object(deserializer))?;
                check(&VALIDATOR, &record).map_err(D::Error::custom)?;
                Ok(record)
            }
        }
    };
}

/// The struct does not have the tag, so the tag is checked and taken out before serde fills it.
macro_rules! tagged {
    ($type:ident $fields:ident $tag:literal) => {
        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                static VALIDATOR: LazyLock<Validator> =
                    LazyLock::new(|| validator(stringify!($type)));
                let mut record = checked_json(deserializer, &VALIDATOR)?;
                if let Value::Object(fields) = &mut record {
                    fields.remove($tag);
                }
                $fields::deserialize(record).map_err(D::Error::custom)
            }
        }
    };
}

/// The contract has no rule for what is around the `T`, so serde alone reads it.
macro_rules! plain {
    ($type:ident<$of:ident> $fields:ident) => {
        impl<'de, $of: Deserialize<'de>> Deserialize<'de> for $type<$of> {
            fn deserialize<__D: Deserializer<'de>>(deserializer: __D) -> Result<Self, __D::Error> {
                $fields::deserialize(Object(deserializer))
            }
        }
    };
}

/// The schema checks everything around the `T`. The type that the code chose reads the `T` itself.
macro_rules! generic {
    ($type:ident<$of:ident> $fields:ident) => {
        impl<'de, $of: Deserialize<'de>> Deserialize<'de> for $type<$of> {
            fn deserialize<__D: Deserializer<'de>>(deserializer: __D) -> Result<Self, __D::Error> {
                static VALIDATOR: LazyLock<Validator> =
                    LazyLock::new(|| validator(stringify!($type)));
                let record = checked_json(deserializer, &VALIDATOR)?;
                $fields::deserialize(record).map_err(__D::Error::custom)
            }
        }
    };
}

/// Reads the type that the tag names.
macro_rules! one_of {
    ($type:ident $tag:literal: $($value:pat => $variant:ident,)+) => {
        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                static VALIDATOR: LazyLock<Validator> =
                    LazyLock::new(|| validator(stringify!($type)));
                let record = checked_json(deserializer, &VALIDATOR)?;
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
plain! { DataResponse<T> DataResponse_ }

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
plain! { PagedResponse<T> PagedResponse_ }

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
