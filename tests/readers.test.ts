import assert from "node:assert/strict";
import { globSync } from "node:fs";
import { test } from "node:test";

const files = globSync([
  "packages/*/index.js",
  "crates/generator/tests/sample/packages/*/index.js",
]);

for (const file of files) {
  // JavaScript cannot read every pattern that Rust can. This finds one when it is written.
  test(`every schema of ${file} works in JavaScript`, async (context) => {
    const warnings = context.mock.method(console, "warn", () => {});
    const readers = await import(`../${file}`);
    for (const [name, read] of Object.entries(readers)) {
      if (typeof read !== "function") continue;
      try {
        read(undefined);
      } catch (error) {
        assert.match(String(error), /^Error: \/: must /, name);
      }
    }
    assert.equal(warnings.mock.callCount(), 0);
  });
}
