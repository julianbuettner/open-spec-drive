//! File selection (specs/detection/files.md).

use test_detection::Language;

#[test]
fn detect_020_rust_sources_end_in_rs() {
    let rust = Language::Rust;
    assert!(rust.is_source_file("src/lib.rs"));
    assert!(rust.is_source_file("build.rs"));
    for path in ["src/lib.rs.bak", "Cargo.toml", "clippy.toml", "src/a.ts"] {
        assert!(!rust.is_source_file(path), "{path}");
    }
}

#[test]
fn detect_020_typescript_sources_end_in_ts_tsx_mts_or_cts() {
    let typescript = Language::TypeScript;
    for path in [
        "a.test.ts",
        "src/Page.test.tsx",
        "a.mts",
        "a.cts",
        "types.d.ts",
    ] {
        assert!(typescript.is_source_file(path), "{path}");
    }
    for path in [
        "a.test.js",
        "a.jsx",
        "a.mjs",
        "a.ts.map",
        "a.rs",
        "tsconfig.json",
    ] {
        assert!(!typescript.is_source_file(path), "{path}");
    }
}

#[test]
fn detect_020_csharp_sources_end_in_cs() {
    let csharp = Language::CSharp;
    for path in [
        "CartTests.cs",
        "tests/Shop.Tests/CartTests.cs",
        "Program.g.cs",
    ] {
        assert!(csharp.is_source_file(path), "{path}");
    }
    for path in [
        "build.csx",
        "Pages/Index.razor",
        "Views/Home.cshtml",
        "Shop.csproj",
        "Shop.sln",
        "a.rs",
        "a.ts",
    ] {
        assert!(!csharp.is_source_file(path), "{path}");
    }
    assert!(!Language::Rust.is_source_file("a.cs"));
    assert!(!Language::TypeScript.is_source_file("a.cs"));
}

#[test]
fn detect_021_skips_build_output_of_the_language() {
    assert!(Language::Rust.is_skipped_folder("target"));
    assert!(Language::TypeScript.is_skipped_folder("dist"));
    assert!(Language::CSharp.is_skipped_folder("bin"));
    assert!(Language::CSharp.is_skipped_folder("obj"));
    assert!(!Language::Rust.is_skipped_folder("dist"));
    assert!(!Language::TypeScript.is_skipped_folder("target"));
    for name in ["bin", "obj"] {
        assert!(!Language::Rust.is_skipped_folder(name), "{name}");
        assert!(!Language::TypeScript.is_skipped_folder(name), "{name}");
    }
    for name in ["target", "dist"] {
        assert!(!Language::CSharp.is_skipped_folder(name), "{name}");
    }
}

#[test]
fn detect_021_skips_installed_packages_in_every_language() {
    for language in Language::ALL {
        assert!(language.is_skipped_folder("node_modules"));
        for name in [
            "src",
            "tests",
            "targets",
            "node_module",
            "build",
            "objects",
            "Bin",
        ] {
            assert!(!language.is_skipped_folder(name), "{name}");
        }
    }
}
