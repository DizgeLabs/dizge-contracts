// The rules that a type of TypeScript cannot say. The reader checks them with the JSON Schema.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  readImageDto,
  readImagePlace,
  readImageSize,
  readListImagesQuery,
  readPreviewRequest,
  readResizeAttempt,
  readSearchImagesRequest,
  readUpdateImageRequest,
} from "dizge-contracts-sample-images";

import { ID, TIME, image, problemsOf, size } from "./records.ts";

type Read = (value: unknown) => unknown;

/** The record is fine with each of the changes. */
function assertFine(read: Read, record: object, changes: object[]) {
  for (const change of changes) {
    const value = { ...record, ...change };
    assert.deepEqual(read(value), value);
  }
}

/** Each of the changes breaks one rule. The only problem starts with the text next to it. */
function assertRefused(read: Read, record: object, cases: [object, string][]) {
  for (const [change, expected] of cases) {
    const problems = problemsOf(read, { ...record, ...change });
    const about = `${JSON.stringify(change)}: ${problems.join("\n")}`;
    assert.equal(problems.length, 1, about);
    assert.ok(problems[0]?.startsWith(expected), about);
  }
}

test("a number stays between its limits", () => {
  assertFine(readImageSize, size, [
    { width: 1, height: 9000 },
    { scale: 0 },
    { scale: 4 },
  ]);
  assertRefused(readImageSize, size, [
    [{ width: 0 }, "/width: must be >= 1"],
    [{ height: 9001 }, "/height: must be <= 9000"],
    [{ scale: -0.1 }, "/scale: must be >= 0"],
    [{ scale: 4.1 }, "/scale: must be <= 4"],
  ]);
});

test("a text has a length and a pattern", () => {
  assertFine(readUpdateImageRequest, {}, [
    { name: "beach-2026", caption: "Sea" },
    // A wave is one character, though it takes two units in JavaScript and four bytes in Rust.
    { name: "a".repeat(20), caption: "🌊".repeat(9) },
  ]);
  assertRefused(readUpdateImageRequest, {}, [
    [{ name: "My beach" }, "/name: must match pattern"],
    [{ name: "beach\n" }, "/name: must match pattern"],
    [{ name: "a".repeat(21) }, "/name: must NOT have more than 20 characters"],
    [{ caption: "🌊🌊" }, "/caption: must NOT have fewer than 3 characters"],
    [
      { caption: "ten waves!" },
      "/caption: must NOT have more than 9 characters",
    ],
  ]);
});

test("a text that is not blank has more than white space", () => {
  assertRefused(readUpdateImageRequest, {}, [
    [{ caption: "   " }, "/caption: must match pattern"],
    [{ caption: "\t\r\n" }, "/caption: must match pattern"],
    [{ caption: "\u00a0\u2003\u3000" }, "/caption: must match pattern"],
  ]);
  assertFine(readUpdateImageRequest, {}, [{ caption: "  a  " }]);
});

test("a list has a length and no value twice", () => {
  assertFine(readImageSize, size, [
    { colors: ["red"] },
    { colors: ["red", "blue"] },
  ]);
  assertRefused(readImageSize, size, [
    [{ colors: [] }, "/colors: must NOT have fewer than 1 items"],
    [{ colors: ["a", "b", "c"] }, "/colors: must NOT have more than 2 items"],
    [{ colors: ["a", "a"] }, "/colors: must NOT have duplicate items"],
  ]);
  assertRefused(readImageDto, image, [
    [{ tags: [] }, "/tags: must NOT have fewer than 1 items"],
    [{ tags: ["sea", "s"] }, "/tags/1: must NOT have fewer than 2 characters"],
    [
      { tags: ["sea", "seahorses"] },
      "/tags/1: must NOT have more than 8 characters",
    ],
  ]);
});

test("a uuid and a timestamp have one form", () => {
  assertFine(readImageDto, image, [
    { imageId: ID.replace("0190b0c8", "0190B0C8") },
    { uploadedAt: "2026-12-31T09:00:00Z" },
    { uploadedAt: "2026-12-31T23:59:59.5+03:00" },
  ]);
  for (const imageId of [
    "7",
    ID.replaceAll("-", ""),
    ID.replace("-", ""),
    `{${ID}}`,
  ]) {
    assertRefused(readImageDto, image, [
      [{ imageId }, "/imageId: must match pattern"],
    ]);
  }
  for (const uploadedAt of [
    "tomorrow",
    "2026-12-31",
    "2026-12-31T09:00:00",
    "2026-13-31T09:00:00Z",
    "2026-12-31T24:00:00Z",
    "2026-12-31T09:00:00.1234567Z",
    "2026-12-31 09:00:00Z",
  ]) {
    assertRefused(readImageDto, image, [
      [{ uploadedAt }, "/uploadedAt: must match pattern"],
    ]);
  }
});

test("a value decides what other fields hold", () => {
  const waiting = { startedAt: null, finishedAt: null };
  const failed = { status: "failed", error: "timeout", startedAt: null };

  assertFine(readImageDto, image, [
    { ...waiting, status: "queued" },
    { ...waiting, status: "paused" },
    { status: "resizing", finishedAt: null },
    failed,
  ]);
  assertRefused(readImageDto, image, [
    [{ status: "queued", startedAt: null }, "/finishedAt: must be null"],
    [{ status: "paused", finishedAt: null }, "/startedAt: must be null"],
    [{ status: "resizing" }, "/finishedAt: must be null"],
    [{ startedAt: null }, "/startedAt: must be string"],
    [{ error: "timeout" }, "/error: must be null"],
    [{ status: "failed" }, "/error: must be equal to one of"],
    [{ ...failed, finishedAt: null }, "/finishedAt: must be string"],
  ]);
});

test("a field that a table describes is there", () => {
  const place = { folderId: null };

  assertFine(readImagePlace, place, [{}, { folderId: ID, position: 3 }]);
  assertRefused(readImagePlace, place, [
    [{ folderId: ID }, "/: must have required property 'position'"],
    [{ position: 3 }, "/position: must be absent"],
  ]);
});

test("null decides what other fields hold", () => {
  const inAFolder = { folderId: ID, folderName: "2026" };

  assertFine(readImageDto, image, [inAFolder, { ...inAFolder, position: 0 }]);
  assertRefused(readImageDto, image, [
    [{ position: 3 }, "/position: must be absent"],
    [{ folderName: "2026" }, "/folderName: must be null"],
    [{ folderId: ID }, "/folderName: must be string"],
    [{ ...inAFolder, position: -1 }, "/position: must be >= 0"],
  ]);

  const attempt = { error: null, retryAt: null };
  assertFine(readResizeAttempt, attempt, [
    {},
    { error: "unreadable" },
    { error: "too-large" },
    { error: "too-large", retryAt: TIME },
    { error: "timeout", retryAt: TIME },
  ]);
  assertRefused(readResizeAttempt, attempt, [
    [{ retryAt: TIME }, "/retryAt: must be null"],
    [{ error: "unreadable", retryAt: TIME }, "/retryAt: must be null"],
    [{ error: "timeout" }, "/retryAt: must be string"],
  ]);
});

test("a value decides which type of a union a field holds", () => {
  const photo = { type: "photo", width: 640 };
  const sketch = { type: "sketch" };
  const link = { url: "https://a.b/c" };
  const request = { kind: "any", media: null };

  assertFine(readPreviewRequest, request, [
    { kind: "photo", media: photo, size },
    { kind: "drawing", media: sketch },
    { kind: "drawing", media: { type: "painting", colors: [] } },
    { media: link },
    { kind: "none" },
  ]);
  assertRefused(readPreviewRequest, request, [
    [{ kind: "photo" }, "/media: must be object"],
    [{ kind: "drawing", media: photo }, "/media/type: must be equal to one of"],
    [{ kind: "drawing", media: link }, "/media: must have required property"],
    [{ kind: "none", media: photo }, "/media: must be null"],
    [{ kind: "none", size }, "/size: must be absent"],
  ]);
  const problems = problemsOf(readPreviewRequest, {
    kind: "photo",
    media: sketch,
  });
  assert.ok(problems.includes("/media/type: must be equal to constant: photo"));
});

test("at most one of some fields has a value", () => {
  assertFine(readListImagesQuery, {}, [
    {},
    { cursor: "a" },
    { page: 1 },
    { before: TIME },
    { cursor: "a", before: null },
  ]);
  assertRefused(readListImagesQuery, {}, [
    [{ cursor: "a", page: 1 }, "/: must NOT be valid"],
    [{ cursor: "a", before: TIME }, "/: must NOT be valid"],
    [{ page: 1, before: TIME }, "/: must NOT be valid"],
  ]);
});

test("a type in JSON Schema is checked in a record", () => {
  const request = { search: { text: "sea" } };

  assertFine(readSearchImagesRequest, request, [
    { filter: null },
    { filter: { tag: "sea" } },
    { filter: [{ tag: "sea" }, [{ tag: "sun" }]] },
  ]);
  for (const filter of ["sea", { tag: "s" }, [[{ tag: 7 }]]]) {
    const problems = problemsOf(readSearchImagesRequest, {
      ...request,
      filter,
    });
    assert.ok(problems.every((problem) => problem.startsWith("/filter")));
  }
});

test("a type of another contract is checked too", () => {
  assertRefused(readSearchImagesRequest, { search: { text: "sea" } }, [
    [{ search: { text: " " } }, "/search/text: must match pattern"],
    [{ without: ["sun", ""] }, "/without/1: must match pattern"],
    [
      { search: { text: "sea", order: "best" } },
      "/search/order: must be equal to one of the allowed values: newest, oldest",
    ],
  ]);
});

test("every problem is named at once, with its place", () => {
  const sizes = [size, { ...size, width: 0, scale: 5 }];

  assert.deepEqual(problemsOf(readImageDto, { ...image, sizes }), [
    "/sizes/1/scale: must be <= 4",
    "/sizes/1/width: must be >= 1",
  ]);
});
