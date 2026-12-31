// TypeScript gives the same answer as Rust, also for JSON that nobody thought of.
//
// The JSON and the answers come from `agreement.rs` of the Rust package, so this test needs Cargo.

import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import * as sample from "dizge-contracts-sample-images";

type Answer = [type: string, record: unknown, accepted: boolean];

function answersOfRust(file: string): Answer[] {
  const command =
    "test --locked --package dizge-contracts-sample-images --test unit agreement";
  execFileSync("cargo", command.split(" "), {
    cwd: import.meta.dirname,
    env: { ...process.env, AGREEMENT_FILE: file },
    stdio: "pipe",
  });
  return JSON.parse(readFileSync(file, "utf8")) as Answer[];
}

function accepts(read: (value: unknown) => unknown, record: unknown): boolean {
  try {
    read(record);
    return true;
  } catch (error) {
    // Any other error is a mistake in the reader.
    assert.match(String(error), /^Error: \//);
    return false;
  }
}

test("TypeScript and Rust agree", (context) => {
  const folder = mkdtempSync(join(tmpdir(), "agreement-"));
  context.after(() => rmSync(folder, { recursive: true }));

  const answers = answersOfRust(join(folder, "answers.json"));
  assert.ok(answers.length > 1000);
  const readers = new Map<string, unknown>(Object.entries(sample));
  for (const [type, record, accepted] of answers) {
    const read = readers.get(`read${type}`);
    assert.ok(typeof read === "function", type);
    const answer = accepts((value) => read(value), record);
    assert.equal(answer, accepted, `${type}: ${JSON.stringify(record)}`);
  }
});
