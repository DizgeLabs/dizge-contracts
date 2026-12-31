//! Generated from contracts/sample-images. Do not edit.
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

const FILE: &str = "sample-images.json";

/// The JSON Schema of this contract and of each one it uses, by file name.
pub fn schemas() -> BTreeMap<&'static str, &'static str> {
    let mut schemas = BTreeMap::from([(FILE, include_str!("schema.json"))]);
    schemas.extend(dizge_contracts_sample_text_search::schemas());
    schemas
}

#[derive(Deserialize)]
#[serde(remote = "Folder", deny_unknown_fields)]
struct Folder_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub name: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub folders: Vec<Folder>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "imageIds")]
    pub image_ids: Option<Vec<String>>,
}
checked! { Folder Folder_ }

#[derive(Deserialize)]
#[serde(remote = "CreateImageRequest", deny_unknown_fields)]
struct CreateImageRequest_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub name: ImageName,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub media: Media,
    #[serde(default, deserialize_with = "present")]
    pub metadata: Option<Metadata>,
}
checked! { CreateImageRequest CreateImageRequest_ }

#[derive(Deserialize)]
#[serde(remote = "Draft", deny_unknown_fields)]
#[serde(bound = "T: Deserialize<'de>")]
struct Draft_<T> {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub content: T,
    #[serde(default, deserialize_with = "present")]
    pub earlier: Option<Option<Vec<T>>>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub preview: ImageSize,
}
plain! { Draft<T> Draft_ }

#[derive(Deserialize)]
#[serde(remote = "ImageDto", deny_unknown_fields)]
struct ImageDto_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "imageId")]
    pub image_id: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub name: ImageName,
    #[serde(default, deserialize_with = "present")]
    pub caption: Option<Option<String>>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub status: ImageStatus,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "uploadedAt")]
    pub uploaded_at: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "startedAt")]
    pub started_at: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "finishedAt")]
    pub finished_at: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub error: Option<ImageError>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "folderId")]
    pub folder_id: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "folderName")]
    pub folder_name: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub position: Option<i64>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub sizes: Vec<ImageSize>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub tags: Option<Tags>,
}
checked! { ImageDto ImageDto_ }

text! {
    ImageStatus:
    "queued" => Queued,
    "paused" => Paused,
    "resizing" => Resizing,
    "done" => Done,
    "failed" => Failed,
}

text! {
    ImageError:
    "too-large" => TooLarge,
    "unreadable" => Unreadable,
    "timeout" => Timeout,
}

#[derive(Deserialize)]
#[serde(remote = "FilterByTag", deny_unknown_fields)]
struct FilterByTag_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub tag: Tag,
}
checked! { FilterByTag FilterByTag_ }

#[derive(Deserialize)]
#[serde(remote = "ImageSize", deny_unknown_fields)]
struct ImageSize_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub width: Pixels,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub height: Pixels,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub scale: f64,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub format: ImageSizeFormat,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub public: bool,
    #[serde(default, deserialize_with = "present")]
    pub colors: Option<Vec<String>>,
}
checked! { ImageSize ImageSize_ }

text! {
    ImageSizeFormat:
    "png" => Png,
    "webp" => Webp,
}

#[derive(Deserialize)]
#[serde(remote = "ListImagesQuery", deny_unknown_fields)]
struct ListImagesQuery_ {
    #[serde(default, deserialize_with = "present")]
    pub status: Option<ImageStatus>,
    #[serde(default, deserialize_with = "present")]
    pub cursor: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub page: Option<i64>,
    #[serde(default, deserialize_with = "present")]
    pub before: Option<Option<String>>,
}
checked! { ListImagesQuery ListImagesQuery_ }

#[derive(Deserialize)]
#[serde(remote = "Metadata")]
struct Metadata_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub camera: String,
    #[serde(default, deserialize_with = "present")]
    pub lens: Option<serde_json::Map<String, serde_json::Value>>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub raw: serde_json::Value,
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}
rest! { rest_of_Metadata "camera" "lens" "raw" }
checked! { Metadata Metadata_ }

#[derive(Deserialize)]
#[serde(remote = "OddNames", deny_unknown_fields)]
struct OddNames_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "type")]
    pub type_: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "self")]
    pub self_: OddNamesSelf,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "2x")]
    pub _2x: bool,
    #[serde(default, deserialize_with = "present")]
    #[serde(rename = "x-image.id")]
    pub x_image_id: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "imageURL")]
    pub image_url: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub constructor: serde_json::Value,
}
checked! { OddNames OddNames_ }

text! {
    OddNamesSelf:
    "self" => Self_,
    "2" => _2,
    "low-light" => LowLight,
}

#[derive(Deserialize)]
#[serde(remote = "PreviewRequest", deny_unknown_fields)]
struct PreviewRequest_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub kind: PreviewRequestKind,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub media: Option<Media>,
    #[serde(default, deserialize_with = "present")]
    pub size: Option<ImageSize>,
}
checked! { PreviewRequest PreviewRequest_ }

text! {
    PreviewRequestKind:
    "photo" => Photo,
    "drawing" => Drawing,
    "any" => Any,
    "none" => None,
}

#[derive(Deserialize)]
#[serde(remote = "ResizeAttempt", deny_unknown_fields)]
struct ResizeAttempt_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub error: Option<ImageError>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "retryAt")]
    pub retry_at: Option<String>,
}
checked! { ResizeAttempt ResizeAttempt_ }

#[derive(Deserialize)]
#[serde(remote = "SearchAnswer", deny_unknown_fields)]
#[serde(bound = "T: Deserialize<'de>")]
struct SearchAnswer_<T> {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub best: Option<T>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub others: Vec<T>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub total: i64,
}
generic! { SearchAnswer<T> SearchAnswer_ }

#[derive(Deserialize)]
#[serde(remote = "SearchImagesRequest", deny_unknown_fields)]
struct SearchImagesRequest_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub search: dizge_contracts_sample_text_search::SearchRequest,
    #[serde(default, deserialize_with = "present")]
    pub without: Option<Vec<dizge_contracts_sample_text_search::SearchText>>,
    #[serde(default, deserialize_with = "present")]
    pub filter: Option<Option<ImageFilter>>,
}
checked! { SearchImagesRequest SearchImagesRequest_ }

#[derive(Deserialize)]
#[serde(remote = "UpdateImageRequest", deny_unknown_fields)]
struct UpdateImageRequest_ {
    #[serde(default, deserialize_with = "present")]
    pub name: Option<ImageName>,
    #[serde(default, deserialize_with = "present")]
    pub caption: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub tags: Option<Option<Tags>>,
}
checked! { UpdateImageRequest UpdateImageRequest_ }

one_of! {
    Drawing "type":
    Some("sketch") => Sketch,
    Some("painting") => Painting,
}

#[derive(Deserialize)]
#[serde(remote = "Sketch", deny_unknown_fields)]
struct Sketch_ {}
tagged! { Sketch Sketch_ "type" }

#[derive(Deserialize)]
#[serde(remote = "Painting")]
struct Painting_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub colors: Vec<String>,
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}
rest! { rest_of_Painting "type" "colors" }
tagged! { Painting Painting_ "type" }

#[derive(Deserialize)]
#[serde(remote = "Link", deny_unknown_fields)]
struct Link_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub url: String,
}
checked! { Link Link_ }

one_of! {
    Media "type":
    Some("photo") => Photo,
    Some("sketch") | Some("painting") => Drawing,
    None => Link,
}

#[derive(Deserialize)]
#[serde(remote = "Photo", deny_unknown_fields)]
struct Photo_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub width: Pixels,
    #[serde(default, deserialize_with = "present")]
    pub metadata: Option<Option<Metadata>>,
}
tagged! { Photo Photo_ "type" }

#[derive(Deserialize)]
#[serde(remote = "ImagePlace", deny_unknown_fields)]
struct ImagePlace_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "folderId")]
    pub folder_id: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub position: Option<i64>,
}
checked! { ImagePlace ImagePlace_ }

one_of! {
    ImageSource "type":
    Some("file") => UploadedFile,
    Some("web") => WebAddress,
}

#[derive(Deserialize)]
#[serde(remote = "UploadedFile", deny_unknown_fields)]
struct UploadedFile_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "fileName")]
    pub file_name: String,
}
tagged! { UploadedFile UploadedFile_ "type" }

#[derive(Deserialize)]
#[serde(remote = "WebAddress", deny_unknown_fields)]
struct WebAddress_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub url: String,
}
tagged! { WebAddress WebAddress_ "type" }

#[derive(Deserialize)]
#[serde(remote = "ImageVersion", deny_unknown_fields)]
struct ImageVersion_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "imageId")]
    pub image_id: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "madeFrom")]
    pub made_from: Option<Box<ImageVersion>>,
}
checked! { ImageVersion ImageVersion_ }

#[derive(Deserialize)]
#[serde(remote = "RenameImageRequest", deny_unknown_fields)]
struct RenameImageRequest_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub name: ImageName,
    #[serde(default, deserialize_with = "present")]
    pub note: Option<Option<String>>,
}
checked! { RenameImageRequest RenameImageRequest_ }

#[derive(Deserialize)]
#[serde(remote = "ResizeJob", deny_unknown_fields)]
struct ResizeJob_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub status: ResizeJobStatus,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "finishedAt")]
    pub finished_at: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub error: Option<String>,
}
checked! { ResizeJob ResizeJob_ }

text! {
    ResizeJobStatus:
    "queued" => Queued,
    "done" => Done,
    "failed" => Failed,
}

#[derive(Deserialize)]
#[serde(remote = "ImageResizedData", deny_unknown_fields)]
struct ImageResizedData_ {
    #[serde(deserialize_with = "Deserialize::deserialize")]
    #[serde(rename = "imageId")]
    pub image_id: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub sizes: Vec<ImageSize>,
}
checked! { ImageResizedData ImageResizedData_ }
