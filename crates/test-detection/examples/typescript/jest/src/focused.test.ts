import { expect, fit, test } from "@jest/globals";

import { Queue } from "./queue";

// Focused tests, so the runner skips the others of this file.
test.only("a focused test", () => {
  expect(new Queue<number>().size).toBe(0);
});

fit("focused with fit", () => {
  expect(new Queue<number>().pop()).toBeUndefined();
});

test("skipped while others are focused", () => {});
