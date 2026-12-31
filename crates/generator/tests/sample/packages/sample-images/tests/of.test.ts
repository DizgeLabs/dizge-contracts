import assert from "node:assert/strict";
import { test } from "node:test";

import {
  readImageDto,
  readSearchAnswer,
  type ImageDto,
  type SearchAnswer,
} from "dizge-contracts-sample-images";

test("the code reads the part that it chooses", () => {
  const answer = readSearchAnswer({ best: null, others: ["sea"], total: 1 });

  assert.deepEqual(answer.others, ["sea"]);
  assert.throws(() => answer.others.map(readImageDto));

  const images: SearchAnswer<ImageDto> = { best: null, others: [], total: 0 };
  assert.deepEqual(readSearchAnswer(images), images);
});

test("everything around that part is checked", () => {
  for (const answer of [
    { best: null, others: [], total: -1 },
    { others: [], total: 0 },
  ]) {
    assert.throws(() => readSearchAnswer(answer));
  }
});
