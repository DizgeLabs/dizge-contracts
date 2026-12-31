// What a record holds: its fields, null and absent, lists and other objects.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  type CreateImageRequest,
  type FilterByTag,
  type Folder,
  type ImageDto,
  type ImageResizedData,
  type ImageSize,
  type ImageStatus,
  type ImageVersion,
  type ListImagesQuery,
  type Metadata,
  type OddNames,
  type PreviewRequest,
  type ResizeAttempt,
  type SearchImagesRequest,
  type UpdateImageRequest,
  readCreateImageRequest,
  readFilterByTag,
  readFolder,
  readImageDto,
  readImageName,
  readImageResizedData,
  readImageSize,
  readImageStatus,
  readImageVersion,
  readListImagesQuery,
  readMetadata,
  readOddNames,
  readPreviewRequest,
  readResizeAttempt,
  readSearchImagesRequest,
  readUpdateImageRequest,
} from "dizge-contracts-sample-images";
import type { SearchRequest } from "dizge-contracts-sample-text-search";

import { ID, TIME, image, problemsOf, size, without } from "./records.ts";

/** Reads the record from its text. Fails when it is not what was written. */
function assertRead<T>(read: (value: unknown) => T, record: T): T {
  const value = read(JSON.parse(JSON.stringify(record)));
  assert.deepEqual(value, record);
  return value;
}

test("a record is read as it was written", () => {
  const search: SearchRequest = { text: "sea", order: "newest" };
  const photo = { type: "photo", width: 640 } as const;

  assertRead<ImageDto>(readImageDto, image);
  assertRead<ImageDto>(readImageDto, {
    ...image,
    folderId: ID,
    folderName: "2026",
    position: 3,
  });
  assertRead<ImageSize>(readImageSize, { ...size, colors: ["red", "blue"] });
  assertRead<ResizeAttempt>(readResizeAttempt, {
    error: "timeout",
    retryAt: TIME,
  });
  assertRead<CreateImageRequest>(readCreateImageRequest, {
    name: "beach",
    media: photo,
  });
  assertRead<PreviewRequest>(readPreviewRequest, {
    kind: "any",
    media: photo,
    size,
  });
  assertRead<ListImagesQuery>(readListImagesQuery, {
    status: "paused",
    page: 2,
  });
  assertRead<SearchImagesRequest>(readSearchImagesRequest, {
    search,
    without: ["sun", "sand"],
  });
  assertRead<FilterByTag>(readFilterByTag, { tag: "sea" });
  assertRead<ImageResizedData>(readImageResizedData, {
    imageId: ID,
    sizes: [],
  });
});

test("a type of another contract is the type of its package", () => {
  const request = { search: { text: "sea", order: "oldest" } };
  const search: SearchRequest = readSearchImagesRequest(request).search;

  assert.deepEqual(search, request.search);
});

test("a type without fields is checked on its own too", () => {
  const status: ImageStatus = readImageStatus("queued");

  assert.equal(status, "queued");
  assert.equal(readImageName("beach"), "beach");
  assert.deepEqual(problemsOf(readImageStatus, "lost"), [
    "/: must be equal to one of the allowed values: queued, paused, resizing, done, failed",
  ]);
  assert.match(problemsOf(readImageName, "Beach")[0]!, /^\/: must match/);
});

test("a field that may be null is still required", () => {
  const fields = ["imageId", "folderId", "error", "tags", "sizes"] as const;

  for (const field of fields) {
    assert.deepEqual(problemsOf(readImageDto, without(image, field)), [
      `/: must have required property '${field}'`,
    ]);
  }
  assert.deepEqual(problemsOf(readMetadata, { camera: "K1" }), [
    "/: must have required property 'raw'",
  ]);
});

test("a name that the contract does not have is refused", () => {
  const gif = { ...size, format: "gif" };

  assert.deepEqual(problemsOf(readImageDto, { ...image, color: "red" }), [
    "/: must NOT have additional properties: color",
  ]);
  assert.deepEqual(problemsOf(readImageDto, { ...image, sizes: [size, gif] }), [
    "/sizes/1/format: must be equal to one of the allowed values: png, webp",
  ]);
});

test("a name that the contract does not have does not compile", () => {
  // @ts-expect-error: there is no such status
  const status: ImageStatus = "lost";
  // @ts-expect-error: there is no such field
  const change: UpdateImageRequest = { colour: "red" };
  // @ts-expect-error: a name is never null
  const nameless: UpdateImageRequest = { name: null };
  // @ts-expect-error: the camera is missing
  const metadata: Metadata = { raw: 1 };

  assert.throws(() => readImageStatus(status));
  assert.throws(() => readUpdateImageRequest(change));
  assert.throws(() => readUpdateImageRequest(nameless));
  assert.throws(() => readMetadata(metadata));
});

test("a value of another kind is refused", () => {
  const cases: [object, string][] = [
    [{ imageId: 7 }, "/imageId: must be string"],
    [{ imageId: null }, "/imageId: must be string"],
    [{ sizes: size }, "/sizes: must be array"],
    [{ sizes: [null] }, "/sizes/0: must be object"],
    [{ tags: "sea" }, "/tags: must be array"],
    [{ tags: ["sea", 7] }, "/tags/1: must be string"],
    [{ sizes: [{ ...size, width: 1.5 }] }, "/sizes/0/width: must be integer"],
    [{ sizes: [{ ...size, width: "640" }] }, "/sizes/0/width: must be integer"],
    [{ sizes: [{ ...size, scale: "1" }] }, "/sizes/0/scale: must be number"],
    [{ sizes: [{ ...size, public: "y" }] }, "/sizes/0/public: must be boolean"],
  ];

  for (const [changes, problem] of cases) {
    const problems = problemsOf(readImageDto, { ...image, ...changes });
    assert.deepEqual(problems, [problem]);
  }
  assert.deepEqual(problemsOf(readFilterByTag, ["sea"]), ["/: must be object"]);
  assert.deepEqual(problemsOf(readFilterByTag, undefined), [
    "/: must be object",
  ]);
});

test("absent and null are two things", () => {
  const empty: UpdateImageRequest = { caption: null, tags: null };

  assert.equal("caption" in readUpdateImageRequest({}), false);
  assertRead(readUpdateImageRequest, empty);
  assertRead<UpdateImageRequest>(readUpdateImageRequest, { caption: "Sea" });
  assert.deepEqual(problemsOf(readUpdateImageRequest, { name: null }), [
    "/name: must be string",
  ]);
});

test("an object may hold objects of its own type", () => {
  const beach: Folder = { name: "beach", folders: [], imageIds: [ID, ID] };
  const year: Folder = { name: "2026", folders: [beach], imageIds: null };

  assert.equal(assertRead(readFolder, year).folders[0]?.imageIds?.length, 2);
  const broken = { ...year, folders: [{ ...beach, imageIds: ["7"] }] };
  const [problem] = problemsOf(readFolder, broken);
  assert.match(problem!, /^\/folders\/0\/imageIds\/0: must match pattern/);
});

test("an open object keeps the fields that the contract does not name", () => {
  const metadata: Metadata = {
    camera: "K1",
    lens: { mm: 35 },
    raw: [1, { a: null }],
    zoom: 2,
  };

  const read = assertRead(readMetadata, metadata);
  assert.equal(read.zoom, 2);
  assert.equal(read.lens?.mm, 35);
  assertRead<Metadata>(readMetadata, { camera: "K1", raw: null });
  assert.deepEqual(problemsOf(readMetadata, { ...metadata, lens: [35] }), [
    "/lens: must be object",
  ]);
});

test("a name that is no plain word is written with quotes", () => {
  const names: OddNames = {
    type: "sea",
    self: "2",
    "2x": true,
    "x-image.id": ID,
    imageURL: "https://a.b/c",
    constructor: "me",
  };

  const read = assertRead(readOddNames, names);
  assert.equal(read["2x"], true);
  assert.equal(read["x-image.id"], ID);
  assertRead<OddNames>(readOddNames, { ...names, self: "low-light" });
});

test("an object may be in a field of its own type", () => {
  const first: ImageVersion = { imageId: ID, madeFrom: null };
  const second: ImageVersion = { imageId: ID, madeFrom: first };

  assertRead(readImageVersion, second);
  const broken = { imageId: ID, madeFrom: { ...first, imageId: "7" } };
  const [problem] = problemsOf(readImageVersion, broken);
  assert.match(problem ?? "", /^\/madeFrom\/imageId: must match pattern/);
});
