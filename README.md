# open-spec-drive

```sh
cargo install --locked --git https://github.com/julianbuettner/open-spec-drive
```

Run `spec` from the root of a repository with `specs/config.toml`:

```sh
spec --help
spec validate          # check the format of all specs
spec check             # check the tests and lint rules named after specs, and coverage
spec tests FORMAT-012  # list the tests and lint rules of a spec
```
