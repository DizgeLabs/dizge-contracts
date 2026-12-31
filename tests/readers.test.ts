import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { test } from "node:test";

for (const contract of readdirSync("packages")) {
  // JavaScript cannot read every pattern that Rust can. This finds one when it is written.
  test(`every schema of ${contract} works in JavaScript`, async (context) => {
    const warnings = context.mock.method(console, "warn", () => {});
    const readers = await import(`../packages/${contract}/index.js`);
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
