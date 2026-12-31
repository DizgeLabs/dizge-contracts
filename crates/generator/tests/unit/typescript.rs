//! The TypeScript package of a contract, as text.

use dizge_contracts_generator::Contract;

use crate::check::contract;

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
    let events = "image.resized: { data: ResizedData, subject: id, fields: { id: uuid } }";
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

/** The JSON Schema of this contract and of each one it uses, by file name. */
export const schemas: { [file: string]: object };
"#
    );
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
"#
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
