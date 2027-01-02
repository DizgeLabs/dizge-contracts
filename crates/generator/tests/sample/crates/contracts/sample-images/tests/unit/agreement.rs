//! Rust and the JSON Schema give the same answer, also for JSON that nobody thought of.
//!
//! The test spoils a good record in every place by itself, so a new rule needs no cases of its own.
//! `agreement.test.ts` of the TypeScript package asks for the answers and compares its own with them.

use std::collections::BTreeSet;
use std::{env, fs};

use dizge_contracts_sample_images::*;
use jsonschema::{Registry, RegistryBuilder, Validator};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::records::{ID, TIME, image, size, with, without};

const FILE: &str = "sample-images.json";

/// Types that are another type in Rust, such as `String`. They are checked in the objects that have them.
const ALIASES: [&str; 5] = ["ImageFilter", "ImageName", "Pixels", "Tag", "Tags"];

fn validator(name: &str) -> Validator {
    let schemas = schemas().into_iter().map(|(file, text)| {
        let schema: Value = serde_json::from_str(text).expect("the schema is JSON");
        (format!("json-schema:///{file}"), schema)
    });
    let registry = Registry::new().extend(schemas);
    let registry = registry.and_then(RegistryBuilder::prepare);
    let registry = registry.expect("the schemas are valid");
    let place = format!("json-schema:///{FILE}#/$defs/{name}");
    let options = jsonschema::options().with_registry(&registry);
    options.build(&json!({ "$ref": place })).expect("a type")
}

/// The record with something wrong or unusual in one place, for every place.
///
/// No number here ends with `.0`. Rust refuses `3.0` for an integer, and the schema does not.
fn spoiled(record: &Value) -> Vec<Value> {
    let mut all = vec![
        json!(null),
        json!(true),
        json!(0),
        json!(-1),
        json!(2.5),
        json!(""),
        json!("x"),
        json!([]),
        json!({}),
        json!([record]),
        json!({ "x": record }),
    ];
    match record {
        Value::String(text) => {
            all.push(Value::Object(Map::from_iter([(text.clone(), Value::Null)])));
        }
        Value::Array(items) => {
            for (place, item) in items.iter().enumerate() {
                let mut twice = items.clone();
                twice.push(item.clone());
                all.push(json!(twice));
                for value in spoiled(item) {
                    let mut items = items.clone();
                    items[place] = value;
                    all.push(json!(items));
                }
            }
        }
        Value::Object(fields) => {
            for name in ["unknown", "__proto__", "constructor"] {
                all.push(with(record.clone(), &json!({ name: 1 })));
            }
            for (name, value) in fields {
                all.push(without(record.clone(), name));
                for value in spoiled(value) {
                    all.push(with(record.clone(), &json!({ name: value })));
                }
            }
        }
        _ => {}
    }
    all
}

/// Stands for the part that the code chooses.
#[derive(Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct Anything(Value);

impl Checked for Anything {
    fn check(&self) -> Result<(), String> {
        Ok(())
    }
}

/// Adds the name, the record and whether it was accepted to the answers.
fn assert_agree<T: DeserializeOwned + Checked>(
    name: &str,
    record: &Value,
    answers: &mut Vec<Value>,
) {
    let validator = validator(name);
    assert!(validator.is_valid(record), "{name}: {record}");
    for record in spoiled(record).iter().chain([record]) {
        let read = serde_json::from_str::<T>(&record.to_string());
        let accepted = read.is_ok();
        assert_eq!(
            accepted,
            validator.is_valid(record),
            "{name}: {record}\nRust: {:?}",
            read.as_ref().err()
        );
        // What was read is fine, so it is fine without its JSON too.
        let checked = read.map_or(Ok(()), |read| read.check());
        assert_eq!(checked, Ok(()), "{name}: {record}");
        answers.push(json!([name, record, accepted]));
    }
}

macro_rules! assert_agree {
    ($($type:ident $(<$of:ty>)?: $record:expr,)+) => {{
        let mut answers = Vec::new();
        $(assert_agree::<$type $(<$of>)?>(stringify!($type), &$record, &mut answers);)+
        answers
    }};
}

#[test]
fn rust_and_the_json_schema_agree() {
    let photo = json!({ "type": "photo", "width": 640, "metadata": null });
    let metadata = json!({ "camera": "K1", "lens": { "mm": 35 }, "raw": 1, "zoom": 2 });
    let place = json!({ "folderId": ID, "folderName": "2026", "position": 3 });
    let folder = json!({ "name": "beach", "folders": [], "imageIds": [ID] });
    let version = json!({ "imageId": ID, "madeFrom": null });
    let file = json!({ "type": "file", "fileName": "beach.png" });

    let answers = assert_agree! {
        CreateImageRequest: json!({ "name": "beach", "media": photo, "metadata": metadata }),
        Draft<Anything>: json!({ "content": image(), "earlier": ["sea"], "preview": size() }),
        Drawing: json!({ "type": "sketch" }),
        FilterByTag: json!({ "tag": "sea" }),
        Folder: json!({ "name": "2026", "folders": [folder], "imageIds": null }),
        ImageDto: with(image(), &place),
        ImageError: json!("timeout"),
        ImagePlace: json!({ "folderId": ID, "position": 3 }),
        ImageResizedData: json!({ "imageId": ID, "sizes": [size()] }),
        ImageSize: with(size(), &json!({ "colors": ["red"] })),
        ImageSource: file,
        ImageStatus: json!("done"),
        ImageVersion: json!({ "imageId": ID, "madeFrom": version }),
        Link: json!({ "url": "https://a.b/c" }),
        ListImagesQuery: json!({ "status": "done", "page": 2, "before": null }),
        Media: photo,
        Metadata: metadata,
        OddNames: json!({ "type": "sea", "self": "2", "2x": true, "x-image.id": ID, "imageURL": "a", "constructor": "me" }),
        Painting: json!({ "type": "painting", "colors": ["red"], "frame": "oak" }),
        Photo: json!({ "type": "photo", "width": 640, "metadata": metadata }),
        PreviewRequest: json!({ "kind": "photo", "media": photo, "size": size() }),
        RenameImageRequest: json!({ "name": "beach", "note": "Summer" }),
        ResizeAttempt: json!({ "error": "timeout", "retryAt": TIME }),
        ResizeJob: json!({ "status": "done", "finishedAt": TIME, "error": null }),
        SearchAnswer<Anything>: json!({ "best": image(), "others": ["sea"], "total": 2 }),
        SearchImagesRequest: json!({
            "search": { "text": "sea", "order": "newest" },
            "without": ["sun"],
            "filter": [{ "tag": "sea" }],
        }),
        Sketch: json!({ "type": "sketch" }),
        UpdateImageRequest: json!({ "name": "beach", "caption": "Sea", "tags": ["sea"] }),
        UploadedFile: file,
        WebAddress: json!({ "type": "web", "url": "https://a.b/c" }),
    };

    let checked: BTreeSet<_> = answers.iter().map(|answer| answer[0].as_str()).collect();
    let schemas = schemas();
    let schema: Value = serde_json::from_str(schemas[FILE]).expect("the schema is JSON");
    let types = schema["$defs"].as_object().expect("types");
    let left: Vec<_> = types
        .keys()
        .filter(|name| !checked.contains(&Some(name.as_str())))
        .collect();
    assert_eq!(left, ALIASES, "types without a record above");

    if let Some(file) = env::var_os("AGREEMENT_FILE") {
        fs::write(file, json!(answers).to_string()).expect("the answers are written");
    }
}
