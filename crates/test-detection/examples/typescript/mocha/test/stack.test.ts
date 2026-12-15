import { strict as assert } from "node:assert";

import { Stack } from "../src/stack.ts";

it("starts empty", () => {
  assert.equal(new Stack<number>().pop(), undefined);
});

describe("stack", () => {
  it("pops the last pushed item", () => {
    const stack = new Stack<string>();
    stack.push("a");
    stack.push("b");
    assert.equal(stack.pop(), "b");
  });

  context("peek", () => {
    it("leaves the item on the stack", async () => {
      const stack = new Stack<number>();
      stack.push(1);
      assert.equal(await Promise.resolve(stack.peek()), 1);
      assert.equal(stack.pop(), 1);
    });
  });

  describe.skip("a skipped block", () => {
    it("is skipped with its block", () => {});
  });
});

it(
  "a name on its own line",
  function () {
    this.timeout(1000);
    assert.equal(new Stack<boolean>().peek(), undefined);
  },
);

specify("written with specify", () => {
  assert.ok(new Stack<number>());
});

it.skip("a skipped test", () => {});

xit("skipped with xit", () => {});

it("a pending test without a function");

// it("in a comment", () => {});
const text = 'it("in a string", () => {})';

function itHelper(name: string): number {
  return name.length;
}

it("uses a helper", () => {
  assert.ok(itHelper(text) > 0);
});

// Names that exist only when the tests run.
for (const item of ["x", "y"]) {
  it(`pushes ${item}`, () => {
    const stack = new Stack<string>();
    stack.push(item);
    assert.equal(stack.pop(), item);
  });
}
