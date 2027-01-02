//! The TypeScript package of a contract, as text.

use dizge_contracts_generator::Contract;

use crate::check::contract;
use crate::rust::{ERRORS, FILES, HEADERS, OPERATIONS, assert_parts};

fn images() -> Contract {
    let types = r#"
Image:
  doc: One image.
  fields:
    imageId: uuid
    name?: Name
    takenAt: { type: timestamp | null, doc: Null for a drawing. }
    size: { type: integer, doc: "In bytes.\n\nNever 0." }
    colors: Color[]
    sortBy: { enum: [name, size] }
    x-note?: any
    2d: boolean
Name: { type: string, doc: "Checked by the cron */5." }
Format: { enum: { png: Without loss., webp: } }
Tags: { open: true, fields: { ratio: number, data: object } }
Filter: { schema: {} }
"#;
    let events = "
image.resized: { data: ResizedData, subject: id, doc: Not cut., fields: { id: uuid } }
";
    let files = [
        ("use", "paint: [Color]"),
        ("types", types),
        ("events", events),
    ];
    contract("big-images", &files)
}

#[test]
fn a_contract_becomes_types() {
    assert_eq!(
        images().typescript_types(),
        r#"// Generated from contracts/big-images. Do not edit.

/** One image. */
export interface Image {
    imageId: string;
    name?: Name;
    /** Null for a drawing. */
    takenAt: string | null;
    /** In bytes.
     *
     * Never 0. */
    size: number;
    colors: import("dizge-contracts-paint").Color[];
    sortBy: ImageSortBy;
    "x-note"?: unknown;
    "2d": boolean;
}

export type ImageSortBy =
    | "name"
    | "size";

/** Checked by the cron *\/5. */
export type Name = string;

export type Format =
    /** Without loss. */
    | "png"
    | "webp";

export interface Tags {
    ratio: number;
    data: { [key: string]: unknown };
    /** The fields that the contract does not name. */
    [key: string]: unknown;
}

export type Filter = unknown;

export interface ResizedData {
    id: string;
}

// Each returns the value, or throws an error that names every problem.
export function readImage(value: unknown): Image;
export function readName(value: unknown): Name;
export function readFormat(value: unknown): Format;
export function readTags(value: unknown): Tags;
export function readFilter(value: unknown): Filter;
export function readResizedData(value: unknown): ResizedData;

/** Reads the `data` of an event, by the `type` of the event. */
export const events: {
    /** Not cut. */
    "image.resized": (data: unknown) => ResizedData,
};

/** The JSON Schema of this contract and of each one it uses, by file name. */
export const schemas: { [file: string]: object };
"#
    );
}

#[test]
fn a_type_that_is_one_of_several_is_a_union() {
    let files = contract("images", &[("types", FILES)]);

    assert_parts(
        &files.typescript_types(),
        &[
            "
export interface Image {
    type: \"image\";
    id: string;
}
",
            "
export interface Link {
    url: string;
}
",
            "
/** Seen or played. */
export type Media =
    | Image
    | Video;
",
            "
export type File =
    | Media
    | Link;
",
            "\nexport function readFile(value: unknown): File;\n",
        ],
    );
    assert_parts(
        &files.typescript_reader(),
        &["\nexport const readFile = reader(\"File\");\n"],
    );
}

#[test]
fn a_tag_may_need_quotes() {
    let types = "A: { tag: { x-kind: 'a\"b' }, fields: {} }";
    let types = contract("images", &[("types", types)]).typescript_types();

    assert_parts(&types, &["\n    \"x-kind\": \"a\\\"b\";\n"]);
}

#[test]
fn each_type_has_a_reader() {
    let code = images().typescript_reader();
    let (start, _) = code.split_once("\nconst ajv").expect("ajv is made first");
    let (_, readers) = code.rsplit_once("}\n\n").expect("the readers are last");

    assert_eq!(
        start,
        r#"// Generated from contracts/big-images. Do not edit.

import { Ajv2020 } from "ajv/dist/2020.js";
import { schemas as dizge_contracts_paint } from "dizge-contracts-paint";
import schema from "./schema.js";

const FILE = "big-images.json";
export const schemas = { ...dizge_contracts_paint, [FILE]: schema };
"#
    );
    assert_eq!(
        readers,
        r#"export const readImage = reader("Image");
export const readName = reader("Name");
export const readFormat = reader("Format");
export const readTags = reader("Tags");
export const readFilter = reader("Filter");
export const readResizedData = reader("ResizedData");

export const events = {
    "image.resized": readResizedData,
};
"#
    );
}

#[test]
fn operations_and_errors_become_objects() {
    let files = [("operations", OPERATIONS), ("errors", ERRORS)];
    let images = contract("images", &files);
    let types = images.typescript_types();
    let code = images.typescript_reader();
    let (_, types) = types.split_once("problem.\n").expect("the objects follow");
    let (types, _) = types
        .split_once("\n/** The JSON")
        .expect("the schemas are last");
    let (_, code) = code.rsplit_once("}\n\n").expect("the objects are last");

    assert_eq!(
        types,
        r#"
/** The HTTP API. A `path` starts at the base URL of the service. */
export const operations: {
    /** By name.
     *
     * `query: PageParams`, `returns: page of Image` */
    listImages: { method: "GET", path: "/images" },
    /** `query: Params`, `body: Size`, `returns: Image` */
    resizeImage: { method: "POST", path: "/images/{imageId}/resize" },
};

/** The HTTP status of each error code. */
export const errors: {
    /** No such image. */
    IMAGE_NOT_FOUND: 404,
    IMAGE_LOCKED: 409,
};
"#
    );
    assert_eq!(
        code,
        r#"
export const operations = {
    listImages: { method: "GET", path: "/images" },
    resizeImage: { method: "POST", path: "/images/{imageId}/resize" },
};

export const errors = {
    IMAGE_NOT_FOUND: 404,
    IMAGE_LOCKED: 409,
};
"#
    );
}

#[test]
fn headers_become_an_object() {
    let images = contract("images", &[("headers", HEADERS)]);
    let types = r#"
/** The name of each HTTP header. */
export const headers: {
    /** Who is asking.
     *
     * `type: uuid` */
    X_USER_ID: "x-user-id",
    /** `type: integer` */
    X_IMAGES_LEFT: "x-images-left",
};
"#;
    let code = r#"
export const headers = {
    X_USER_ID: "x-user-id",
    X_IMAGES_LEFT: "x-images-left",
};
"#;

    let written = images.typescript_types();
    assert!(written.contains(types), "{written}");
    let written = images.typescript_reader();
    assert!(written.contains(code), "{written}");
    assert!(
        !contract("images", &[])
            .typescript_types()
            .contains("headers")
    );
}

#[test]
fn a_package_has_the_version_of_its_contract() {
    let mut images = images();
    images.version = "2.3.4".parse().expect("the version is valid");

    assert_eq!(
        images.typescript_manifest(),
        r#"{
  "//": "Generated from contracts/big-images. Do not edit.",
  "name": "dizge-contracts-big-images",
  "version": "2.3.4",
  "description": "The types of the contract big-images",
  "license": "MIT",
  "private": true,
  "type": "module",
  "exports": {
    "types": "./index.d.ts",
    "default": "./index.js"
  },
  "files": [
    "index.d.ts",
    "index.js",
    "schema.js"
  ],
  "dependencies": {
    "ajv": "^8.21.0",
    "dizge-contracts-paint": "workspace:^"
  }
}
"#
    );
}

#[test]
fn an_event_may_have_the_data_of_a_type() {
    let types = ("types", "Image: { fields: { id: uuid } }");
    let events = ("events", "image.added: { data: Image, subject: null }");
    let images = contract("images", &[types, events]);
    let types = images.typescript_types();
    let code = images.typescript_reader();

    assert_eq!(types.matches("export interface Image ").count(), 1);
    assert_eq!(types.matches("export function readImage(").count(), 1);
    assert_eq!(code.matches("export const readImage ").count(), 1);
    assert!(code.contains("\"image.added\": readImage,"), "{code}");
}

#[test]
fn a_part_that_the_code_chooses_is_a_parameter() {
    let types = "Page: { of: T, fields: { items: 'T[]', best: T | null, next?: T } }";
    let images = contract("images", &[("types", types)]);

    assert_parts(
        &images.typescript_types(),
        &[
            "export interface Page<T> {\n    items: T[];\n    best: T | null;\n    next?: T;\n}",
            "export function readPage(value: unknown): Page<unknown>;",
        ],
    );
}
