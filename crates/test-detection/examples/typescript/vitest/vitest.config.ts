import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    // The example has a focused test on purpose (`src/focused.test.ts`); in CI, Vitest
    // would refuse it otherwise.
    allowOnly: true,
  },
});
