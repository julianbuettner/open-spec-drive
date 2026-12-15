import { describe, expect, it, test } from "vitest";

import { discount, identity, total } from "./cart";

test("totals an empty cart", () => {
  expect(total([])).toBe(0);
});

describe("cart", () => {
  it("totals the items", () => {
    expect(total([{ name: "pen", price: 2, quantity: 3 }])).toBe(6);
  });

  describe("discount", () => {
    test("takes off a percentage", async () => {
      await Promise.resolve();
      expect(discount(200, 10)).toBe(180);
    });

    it("rejects more than 100 %", () => {
      expect(() => discount(1, 101)).toThrow(RangeError);
    });
  });
});

test(
  "a name on its own line",
  () => {
    expect(identity(1)).toBe(1);
  },
);

test(`a template literal without substitutions`, () => {
  expect(identity<string>("a")).toBe("a");
});

test.skip("a skipped test", () => {});

test.todo("a test still to write");

it.fails("a test that is expected to fail", () => {
  expect(total([])).toBe(1);
});

test.concurrent("a concurrent test", async () => {
  expect(total([])).toBe(0);
});

// test("in a comment", () => {});
const text = 'test("in a string", () => {})';

function testHelper(name: string): string {
  return name.toUpperCase();
}

test("uses a helper", () => {
  expect(testHelper(text)).toContain("IN A STRING");
});

// Names that exist only when the tests run.
const name = "a name in a variable";
test(name, () => {});

for (const percent of [0, 50]) {
  test(`discounts ${percent} %`, () => {
    expect(discount(100, percent)).toBe(100 - percent);
  });
}

test.each([
  [1, 1, 2],
  [2, 3, 5],
])("adds %i and %i", (a, b, sum) => {
  expect(a + b).toBe(sum);
});

test.skip.concurrent("a member of a member", () => {});

describe.each(["EUR", "USD"])("in %s", (currency) => {
  test("formats the total", () => {
    expect(`${total([])} ${currency}`).toMatch(/^0 /);
  });
});
