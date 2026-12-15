# C# tests

## DETECT-041 A C# method MUST be detected as a test if it has an attribute whose name, without its namespace and its suffix `Attribute`, is `Fact`, `Theory`, `Test`, `TestCase`, `TestCaseSource`, `TestMethod` or `DataTestMethod`.
- Status: implemented
- Verification: test

These are the test attributes of xUnit (`Fact`, `Theory`), NUnit (`Test`, `TestCase`, `TestCaseSource`, `Theory`) and MSTest (`TestMethod`, `DataTestMethod`); a method with only `[TestCase(…)]` is a test in NUnit.
C# allows `[Fact]` to be written as `[FactAttribute]`, `[Xunit.Fact]` or `[global::Xunit.Fact]`, and together with other attributes in one list, such as `[Fact, Trait("Category", "slow")]`.
Tests are detected in classes, records and structs at any depth of nesting, in block and file-scoped namespaces; a local function is no test.
Detection does not evaluate preprocessor symbols: a test or attribute in any branch of an `#if` directive is detected.

### Scenario: Async xUnit test
- WHEN a source file contains `[Fact] public async Task Auth_003_LocksAfterThreeAttempts()`
- THEN the test `Auth_003_LocksAfterThreeAttempts` is detected

## DETECT-042 The name of a C# test MUST be the name of its method, also when an attribute gives it a display name, and its line the line of the method's name.
- Status: implemented
- Verification: test
- Depends on: DETECT-003

Every test method has a name, and C# names tests in PascalCase with underscores, such as `Auth_003_LocksAfterThreeAttempts`, so a test carries a spec ID without an attribute that only detection needs.
A display name, such as `[Fact(DisplayName = "…")]`, `[TestMethod(DisplayName = "…")]` or `[TestCase(…, TestName = "…")]`, replaces the method's name in what the runner lists; detection keeps the method's name.
The `@` of a verbatim identifier, such as `@class`, is not part of the name, as with the runners.

## DETECT-043 An attribute that derives from a test attribute under another name, such as `[SkippableFact]`, or a test attribute renamed by a `using` alias MUST NOT make a method a test.
- Status: implemented
- Verification: test
- Depends on: DETECT-007

Which attribute derives from which is known only from the compiled assemblies that a project references, which detection does without.
The runner lists such tests.

## DETECT-044 A test that a class inherits MUST be detected once, in the class that declares it.
- Status: implemented
- Verification: test
- Depends on: DETECT-036

The .NET runners list the tests of an abstract base class under each class that derives from it, such as `Shop.Tests.SqlStoreTests.Saves` and `Shop.Tests.MemoryStoreTests.Saves`; the source holds one test with one name for its spec.
