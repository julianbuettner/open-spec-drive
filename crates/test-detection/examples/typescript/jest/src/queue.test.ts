import { describe, expect, it, test, xit, xtest } from "@jest/globals";

import { Queue, drain } from "./queue";

test("starts empty", () => {
  expect(new Queue<number>().size).toBe(0);
});

describe("queue", () => {
  it("pops in the order of pushing", () => {
    const queue = new Queue<string>();
    queue.push("a");
    queue.push("b");
    expect(queue.pop()).toBe("a");
  });

  describe("drain", () => {
    test("empties the queue", async () => {
      const queue = new Queue<number>();
      queue.push(1);
      await expect(drain(queue)).resolves.toEqual([1]);
      expect(queue.size).toBe(0);
    });
  });

  describe.skip("a skipped block", () => {
    it("is skipped with its block", () => {});
  });
});

test(
  "a name on its own line",
  () => {
    expect(new Queue<boolean>().pop()).toBeUndefined();
  },
);

test.skip("a skipped test", () => {});

xit("skipped with xit", () => {});

xtest("skipped with xtest", () => {});

test.todo("a test still to write");

test.failing("a test that is expected to fail", () => {
  expect(new Queue<number>().size).toBe(1);
});

test.concurrent("a concurrent test", async () => {
  await expect(drain(new Queue<number>())).resolves.toEqual([]);
});

// it("in a comment", () => {});
const text = 'it("in a string", () => {})';

function itHelper(name: string): number {
  return name.length;
}

test("uses a helper", () => {
  expect(itHelper(text)).toBeGreaterThan(0);
});

// Names that exist only when the tests run.
it.each([1, 2])("pushes %i", (value) => {
  const queue = new Queue<number>();
  queue.push(value);
  expect(queue.pop()).toBe(value);
});

test.each`
  first | second
  ${1}  | ${2}
`("pushes $first and $second", ({ first, second }) => {
  expect(first).toBeLessThan(second);
});
