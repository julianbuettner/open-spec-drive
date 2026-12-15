# Coverage

Tests and lint rules are mapped to specs by name.
Every test framework has names, so no extra metadata is needed.
The `spec` command needs only the test names and the code roots to search, for example a subdirectory of a monorepo.
Detection reads the source code without compiling it, so it takes seconds and needs no toolchain of the project.
Coverage is computed from the code, not stored in spec files: stored coverage goes stale, for example when a test is deleted.
Rust, TypeScript and C# are supported through the same interface.
The detection of each language is the crate `test-detection` (specs DETECT); the code roots, the mapping to specs and the coverage check are the crate `spec-core`.
Example for a later language: Python `test_auth_003_locks_after_5_fails`.
