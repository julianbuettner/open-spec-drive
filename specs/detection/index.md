# Detection

The supported languages and their test frameworks, how tests are found in Rust, TypeScript and C#, the lint rules of `clippy.toml`, which files and folders hold sources, the errors for files that cannot be read, the dependencies that parse them, and the example projects whose tests detection is compared with what their test runners list.

Detection reads one file at a time and needs neither a compiler nor the project's dependencies, so the tests of a repository are found within seconds.
The program passes every file with its path and content; it reads them from disk, from an archive or from a git commit.
