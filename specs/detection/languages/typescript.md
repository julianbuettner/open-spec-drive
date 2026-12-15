# TypeScript tests

## DETECT-012 Every TypeScript call of `it` or `test` whose first argument is a string literal MUST be detected as a test, at any depth, such as inside `describe` blocks.
- Status: implemented
- Verification: test

A test is a call of `it` or `test` in Vitest, Jest and Mocha alike.
The name is the literal's text with its escapes resolved.

### Scenario: Vitest test of a page
- WHEN a `.test.tsx` file contains `test("UI-032: the report starts with status, commit and the numbers", () => {})`
- THEN the test `UI-032: the report starts with status, commit and the numbers` is detected with its file and line

## DETECT-013 A call of a member of `it` or `test`, such as `test.skip`, `it.only` or `test.todo`, MUST be detected as a test as well.
- Status: implemented
- Verification: test

A skipped or focused test is still the test of its spec.
A member of a member, such as `test.skip.each`, and a computed member, such as `test["skip"]`, are not detected.

## DETECT-014 A TypeScript test whose name is not a literal, such as a variable, a template literal with substitutions or a `test.each` table, MUST NOT be detected.
- Status: implemented
- Verification: test

Such a name is built when the tests run and is not known from the source.
A template literal without substitutions, such as `` `CHAT-002 waits` ``, is a literal.
A name with a lone surrogate, which cannot hold a spec ID, is not detected either.

## DETECT-015 Files ending in `.tsx` MUST be parsed with JSX, and other TypeScript files without it.
- Status: implemented
- Verification: test

In a `.ts` file, `<T,>(x: T) => x` is a generic arrow function and `<string>value` a type assertion; in a `.tsx` file, both would be elements.
A file with an unknown extension is parsed as `.ts`.

## DETECT-031 A call of `fit`, `xit` or `xtest`, the focused and skipped forms of `it` and `test` in Jest and Mocha, and of a member of one MUST be detected as a test as well.
- Status: implemented
- Verification: test
- Depends on: DETECT-012, DETECT-013

They are globals beside `test.only` and `test.skip` with the same meaning, and the runners list their tests like any other; a skipped or focused test is still the test of its spec.
Mocha's `specify` and `xspecify` are no tests here (DETECT-012).
