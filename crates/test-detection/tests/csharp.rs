//! C# tests (specs/detection/languages/csharp.md). `csharp/` holds files of modern C# with tests of
//! each framework.

// Tests may panic (BUILD-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use test_detection::{Language, Test};

fn found(source: &str) -> Vec<(String, usize)> {
    let tests = Language::CSharp
        .detect_tests("tests/CartTests.cs", source)
        .unwrap();
    tests
        .into_iter()
        .map(|test| (test.name, test.line))
        .collect()
}

fn names(source: &str) -> Vec<String> {
    found(source).into_iter().map(|(name, _)| name).collect()
}

/// A class with one method per attribute list in `attributes`, named `M0`, `M1`, ….
fn class_with(attributes: &[&str]) -> String {
    let methods: String = attributes
        .iter()
        .enumerate()
        .map(|(i, attribute)| format!("    {attribute} public void M{i}() {{ }}\n"))
        .collect();
    format!("public class T\n{{\n{methods}}}\n")
}

#[test]
fn detect_041_detects_async_xunit_test() {
    let source = "using Xunit;\n\nnamespace Auth.Tests;\n\npublic class LoginTests\n{\n    [Fact] public async Task Auth_003_LocksAfterThreeAttempts()\n    {\n        await Task.Delay(1);\n    }\n}\n";
    let tests = Language::CSharp
        .detect_tests("tests/LoginTests.cs", source)
        .unwrap();
    let expected = Test {
        name: "Auth_003_LocksAfterThreeAttempts".into(),
        file: "tests/LoginTests.cs".into(),
        line: 7,
    };
    assert_eq!(tests, [expected]);
}

#[test]
fn detect_041_detects_the_test_attributes_of_xunit_nunit_and_mstest() {
    let source = class_with(&[
        "[Fact]",
        "[Theory]",
        "[Test]",
        "[TestCase(1, 2)]",
        "[TestCaseSource(nameof(Cases))]",
        "[TestMethod]",
        "[DataTestMethod]",
    ]);
    assert_eq!(names(&source), ["M0", "M1", "M2", "M3", "M4", "M5", "M6"]);
}

#[test]
fn detect_041_detects_attributes_with_suffix_namespace_and_global_alias() {
    let source = class_with(&[
        "[FactAttribute]",
        "[Xunit.Fact]",
        "[global::Xunit.Fact]",
        "[global::Xunit.FactAttribute]",
        "[NUnit.Framework.TestCase(1)]",
        "[Microsoft.VisualStudio.TestTools.UnitTesting.TestMethodAttribute()]",
    ]);
    assert_eq!(names(&source), ["M0", "M1", "M2", "M3", "M4", "M5"]);
}

#[test]
fn detect_041_detects_test_attributes_among_others_in_one_or_several_lists() {
    let source = class_with(&[
        "[Fact, Trait(\"Category\", \"slow\")]",
        "[Trait(\"Category\", \"slow\"), Fact]",
        "[Trait(\"Category\", \"slow\")] [Fact]",
        "[Theory]\n    [InlineData(1)]\n    [InlineData(2)]",
        "[method: Test]",
        "[Test, Category(\"slow\"),]",
    ]);
    assert_eq!(names(&source), ["M0", "M1", "M2", "M3", "M4", "M5"]);
}

#[test]
fn detect_041_other_attributes_and_members_are_no_tests() {
    let source = class_with(&[
        "",
        "[Obsolete]",
        "[SetUp]",
        "[TestInitialize]",
        "[TestFixture]",
        "[Facts]",
        "[Testing]",
        "[Fact.Other]",
        "[InlineData(\"Fact\")]",
    ]);
    assert_eq!(names(&source), Vec::<String>::new());
    let members = "[TestClass]\npublic class T\n{\n    [Test] public int A { get; set; }\n    [Fact] public int b;\n    [Fact] public T() { }\n    [Test] public event Action C;\n}\n";
    assert_eq!(names(members), Vec::<String>::new());
}

#[test]
fn detect_041_detects_tests_in_classes_records_and_structs_at_any_depth() {
    let source = "namespace Shop\n{\n    namespace Tests.Unit\n    {\n        public partial class Outer<T> where T : class\n        {\n            [Fact] public void InClass() { }\n            public struct Inner\n            {\n                [Test] public void InStruct() { }\n            }\n            public record Rec(int Id)\n            {\n                [TestMethod] public void InRecord() { }\n                private record struct Deeper\n                {\n                    [Fact] public void InRecordStruct() { }\n                }\n            }\n        }\n    }\n}\npublic static class WithoutNamespace\n{\n    [Fact] public static void Static() { }\n}\n";
    assert_eq!(
        found(source),
        [
            ("InClass".to_string(), 7),
            ("InStruct".to_string(), 10),
            ("InRecord".to_string(), 14),
            ("InRecordStruct".to_string(), 17),
            ("Static".to_string(), 25),
        ]
    );
}

#[test]
fn detect_041_detects_tests_in_file_scoped_namespaces() {
    let source = "using NUnit.Framework;\n\nnamespace Shop.Tests;\n\n[TestFixture]\npublic class CartTests\n{\n    [Test]\n    public void Cart_001_AddsAnItem() { }\n}\n";
    assert_eq!(found(source), [("Cart_001_AddsAnItem".to_string(), 9)]);
}

#[test]
fn detect_041_a_local_function_or_lambda_is_no_test() {
    let source = "public class T\n{\n    public void Helper()\n    {\n        [Fact] void Local() { }\n        var lambda = [Fact] () => { };\n        Local();\n    }\n}\n";
    assert_eq!(names(source), Vec::<String>::new());
}

#[test]
fn detect_041_detects_test_attributes_under_preprocessor_directives() {
    let source = "public class T\n{\n#if DEBUG\n    [Fact]\n#else\n    [Fact(Skip = \"release\")]\n#endif\n    public void A() { }\n\n#if NET8_0_OR_GREATER\n    [Fact] public void B() { }\n#endif\n}\n";
    assert_eq!(found(source), [("A".to_string(), 8), ("B".to_string(), 11)]);
}

#[test]
fn detect_041_detects_tests_in_modern_csharp() {
    let tests = Language::CSharp
        .detect_tests("tests/CartTests.cs", include_str!("csharp/CartTests.cs"))
        .unwrap();
    let names: Vec<&str> = tests.iter().map(|test| test.name.as_str()).collect();
    assert_eq!(names, ["Cart_001_AddsAnItem", "Cart_002_Doubles"]);
    let tests = Language::CSharp
        .detect_tests(
            "tests/CalculatorTests.cs",
            include_str!("csharp/CalculatorTests.cs"),
        )
        .unwrap();
    let names: Vec<&str> = tests.iter().map(|test| test.name.as_str()).collect();
    assert_eq!(
        names,
        ["Adds", "Waits", "FromSource", "Shows", "Rows", "Throws"]
    );
}

#[test]
fn detect_042_the_name_is_the_method_name_not_the_display_name() {
    let source = class_with(&[
        "[Fact(DisplayName = \"AUTH-001 shown\")]",
        "[Theory(DisplayName = \"AUTH-002 shown\")]",
        "[TestMethod(\"AUTH-003 shown\")]",
        "[TestCase(1, TestName = \"AUTH-004 shown\")]",
        "[Test(Description = \"AUTH-005 shown\")]",
    ]);
    assert_eq!(names(&source), ["M0", "M1", "M2", "M3", "M4"]);
}

#[test]
fn detect_042_the_line_is_the_line_of_the_method_name() {
    let source = "public class T\n{\n    /// <summary>Locks the account.</summary>\n    [Fact(\n        DisplayName = \"locks\")]\n    [Trait(\"a\", \"b\")]\n    public async\n        Task\n        Auth_003_Locks()\n    {\n    }\n}\n";
    assert_eq!(found(source), [("Auth_003_Locks".to_string(), 9)]);
}

#[test]
fn detect_042_the_name_of_a_verbatim_identifier_has_no_at_sign() {
    let source = "public class T\n{\n    [@Fact] public void @class() { }\n}\n";
    assert_eq!(names(source), ["class"]);
}

#[test]
fn detect_042_line_numbers_count_windows_line_breaks_once() {
    let source =
        "// x\r\n\r\npublic class T\r\n{\r\n    [Fact]\r\n    public void A() { }\r\n}\r\n";
    assert_eq!(found(source), [("A".to_string(), 6)]);
}

#[test]
fn detect_043_derived_attributes_are_no_tests() {
    let source = "public class SlowFactAttribute : FactAttribute { }\n\npublic class T\n{\n    [SkippableFact] public void A() { }\n    [SkippableTheory] public void B() { }\n    [SlowFact] public void C() { }\n    [RetryFact(3)] public void D() { }\n}\n";
    assert_eq!(names(source), Vec::<String>::new());
}

#[test]
fn detect_043_attributes_renamed_by_a_using_alias_are_no_tests() {
    let source = "using Check = Xunit.FactAttribute;\nusing Case = NUnit.Framework.TestAttribute;\n\npublic class T\n{\n    [Check] public void A() { }\n    [Case] public void B() { }\n}\n";
    assert_eq!(names(source), Vec::<String>::new());
}

#[test]
fn detect_044_a_test_of_an_abstract_base_class_is_detected_once_where_it_is_declared() {
    let source = "namespace Shop.Tests;\n\npublic abstract class StoreTests<TStore> where TStore : IStore, new()\n{\n    [Fact]\n    public void Saves() { }\n}\n\npublic class SqlStoreTests : StoreTests<SqlStore> { }\n\npublic class MemoryStoreTests : StoreTests<MemoryStore>\n{\n    public override string ToString() => \"memory\";\n}\n";
    assert_eq!(found(source), [("Saves".to_string(), 6)]);
}

#[test]
fn detect_008_csharp_names_in_comments_strings_and_helpers_are_no_tests() {
    let source = r#"public class T
{
    // [Fact] public void A() { }
    /* [Test] */ public void B() { }
    /// <example>[Fact] public void C() { }</example>
    public void D_Helper()
    {
        var text = "[Fact] public void E() { }";
        var verbatim = @"[Test] public void F() { }";
        var raw = """
            [TestMethod] public void G() { }
            """;
    }
}
"#;
    assert_eq!(names(source), Vec::<String>::new());
}
