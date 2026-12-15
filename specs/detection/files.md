# File selection

## DETECT-020 A file MUST count as a Rust source file if its path ends in `.rs`, as a TypeScript source file if it ends in `.ts`, `.tsx`, `.mts` or `.cts`, and as a C# source file if it ends in `.cs`.
- Status: implemented
- Verification: test

`.mts` and `.cts` are TypeScript as ES and CommonJS modules.
JavaScript files are not TypeScript sources, and C# scripts (`.csx`) and Razor files (`.razor`, `.cshtml`) are no C# sources.

## DETECT-021 Folders of build output, `target` for Rust, `dist` for TypeScript and `bin` and `obj` for C#, and the folder of installed packages, `node_modules`, MUST be skipped when looking for source files.
- Status: implemented
- Verification: test

Build output repeats the tests of the sources, and installed packages hold the tests of other projects.
`node_modules` is skipped for every language, as a Rust project can hold a frontend.
`obj` holds the sources that the .NET SDK generates, such as `AssemblyInfo.cs`, and `bin` the build output.
