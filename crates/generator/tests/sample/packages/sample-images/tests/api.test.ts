// What the package knows about the HTTP API, the events and the error codes.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  type ImageResizedData,
  type Photo,
  errors,
  events,
  headers,
  operations,
  schemas,
} from "dizge-contracts-sample-images";

import { ID, problemsOf, size } from "./records.ts";

test("a header has its name", () => {
  const name: "x-images-left" = headers.X_IMAGES_LEFT;

  assert.deepEqual(Object.values(headers), ["idempotency-key", name]);
});

test("an operation has its method and its path", () => {
  const method: "PATCH" = operations.updateImage.method;
  const path: "/images/{imageId}" = operations.updateImage.path;

  assert.deepEqual([method, path], ["PATCH", "/images/{imageId}"]);
  assert.deepEqual(
    Object.entries(operations).map(
      ([name, { method, path }]) => `${name}: ${method} ${path}`,
    ),
    [
      "listFolders: GET /folders",
      "listImages: GET /images",
      "createImage: POST /images",
      "getImage: GET /images/{imageId}",
      "updateImage: PATCH /images/{imageId}",
      "deleteImage: DELETE /images/{imageId}",
      "replaceMetadata: PUT /images/{imageId}/metadata",
      "searchImages: POST /images/search",
    ],
  );
});

test("an error code has the status of its answer", () => {
  const status: 409 = errors.IMAGE_NAME_TAKEN;

  assert.equal(status, 409);
  assert.deepEqual(errors, {
    IMAGE_NOT_FOUND: 404,
    FOLDER_NOT_FOUND: 404,
    IMAGE_NAME_TAKEN: 409,
    FOLDER_NOT_EMPTY: 409,
  });
  // @ts-expect-error: there is no such code
  assert.equal(errors.IMAGE_NOT_FUOND, undefined);
});

test("the data of an event is read by the type of the event", () => {
  const resized: ImageResizedData = { imageId: ID, sizes: [size] };
  const photo: Photo = { type: "photo", width: 640 };
  const names = {
    type: "sea",
    self: "self",
    "2x": false,
    imageURL: "",
    constructor: "",
  };

  assert.deepEqual(events["images.image.resized"](resized), resized);
  assert.deepEqual(events["images.photo.added"](photo), photo);
  assert.deepEqual(events["images.names.changed"](names), names);
  assert.equal(Object.keys(events).length, 3);
  assert.deepEqual(
    problemsOf(events["images.image.resized"], { ...resized, imageId: 7 }),
    ["/imageId: must be string"],
  );
});

test("a package has the schema of each contract it uses", () => {
  assert.deepEqual(Object.keys(schemas), [
    "sample-text-search.json",
    "sample-images.json",
  ]);
});
