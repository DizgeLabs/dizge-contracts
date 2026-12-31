// `oneOf` is a union. The tag of a record says which of its types it is.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  type Link,
  type Media,
  type Painting,
  type Photo,
  type Sketch,
  readCreateImageRequest,
  readDrawing,
  readLink,
  readMedia,
  readPainting,
  readPhoto,
  readSketch,
} from "dizge-contracts-sample-images";

import { problemsOf, without } from "./records.ts";

const photo: Photo = { type: "photo", width: 640 };
const sketch: Sketch = { type: "sketch" };
const painting: Painting = { type: "painting", colors: ["red"], frame: "oak" };
const link: Link = { url: "https://a.b/c" };

/** One thing that only this type has. */
function about(media: Media): string {
  if (!("type" in media)) {
    return media.url;
  }
  switch (media.type) {
    case "photo":
      // @ts-expect-error: only a painting has colors
      assert.equal(media.colors, undefined);
      return String(media.width);
    case "sketch":
      return "a sketch";
    case "painting":
      return media.colors.join(" and ");
    default:
      // A type that the contract gets later does not compile here.
      return media satisfies never;
  }
}

test("each type is read as itself", () => {
  const all: [Media, string][] = [
    [photo, "640"],
    [sketch, "a sketch"],
    [painting, "red"],
    [link, "https://a.b/c"],
  ];

  for (const [media, expected] of all) {
    const read = readMedia(JSON.parse(JSON.stringify(media)));

    assert.deepEqual(read, media);
    assert.equal(about(read), expected);
  }
});

test("a type of a union is read on its own too", () => {
  assert.deepEqual(readPhoto(photo), photo);
  assert.deepEqual(readSketch(sketch), sketch);
  assert.deepEqual(readDrawing(sketch), sketch);
  assert.deepEqual(readLink(link), link);
  assert.equal(readPainting(painting).frame, "oak");

  assert.deepEqual(problemsOf(readPhoto, { ...photo, type: "sketch" }), [
    "/type: must be equal to constant: photo",
  ]);
  assert.deepEqual(problemsOf(readPhoto, without(photo, "type")), [
    "/: must have required property 'type': photo",
  ]);
  assert.deepEqual(problemsOf(readDrawing, photo), [
    "/type: must be equal to one of the allowed values: sketch, painting",
  ]);
  assert.deepEqual(problemsOf(readDrawing, {}), [
    "/: must have required property 'type': sketch, painting",
  ]);
});

test("a record with a wrong tag is refused", () => {
  for (const type of ["foto", "drawing", null, 7]) {
    assert.deepEqual(problemsOf(readMedia, { ...photo, type }), [
      "/type: must be equal to one of the allowed values: photo, sketch, painting",
    ]);
  }
});

test("a record with a wrong tag does not compile", () => {
  // @ts-expect-error: there is no such type
  const wrong: Media = { type: "foto", width: 640 };
  // @ts-expect-error: the tag is missing
  const untagged: Photo = { width: 640 };

  assert.throws(() => readMedia(wrong));
  assert.throws(() => readPhoto(untagged));
});

test("a record without a tag is the type that has none", () => {
  assert.deepEqual(problemsOf(readMedia, without(photo, "type")), [
    "/: must NOT have additional properties: width",
    "/: must have required property 'url'",
  ]);
});

test("the error names only the mistakes of the type that was meant", () => {
  assert.deepEqual(problemsOf(readMedia, { ...link, type: "photo" }), [
    "/: must NOT have additional properties: url",
    "/: must have required property 'width'",
  ]);
});

test("a union in a record is checked too", () => {
  const read = (media: unknown) =>
    readCreateImageRequest({ name: "beach", media }).media;

  assert.equal(about(read(painting)), "red");
  for (const media of [null, [], "photo", {}]) {
    assert.throws(() => read(media), { message: /^\/media: must / });
  }
  assert.deepEqual(problemsOf(read, { ...photo, width: 0 }), [
    "/media/width: must be >= 1",
  ]);
});
