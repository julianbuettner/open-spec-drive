import { expect, test } from "vitest";

import { total } from "./cart";

// A focused test, so the runner skips the others of this file.
test.only("a focused test", () => {
  expect(total([])).toBe(0);
});

test("skipped while another is focused", () => {
  expect(total([])).toBe(0);
});
