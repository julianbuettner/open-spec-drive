import { strict as assert } from "node:assert";

import { Stack } from "../src/stack.ts";

// A focused test: Mocha then runs only focused tests, in every file of the run.
it.only("a focused test", () => {
  assert.equal(new Stack<number>().peek(), undefined);
});
