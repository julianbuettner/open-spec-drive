# Spec format

Specs are Markdown files in the project repository.
The repository is the single source of truth.
Review, history and approval run through merge requests, next to the code the specs describe.
Folders and files group specs for humans, like modules group code; a repository arranges them as it fits, for example the apps of a monorepo at the top and their modules below.
Every folder describes itself in its `index.md`; every other file lists specs.
A domain is a folder with an ID prefix, at any depth; `specs/config.toml` lists the domains, and a spec belongs to the nearest domain folder above its file.
Whether a spec is a business spec or a technical one is a field of the spec, not a folder, so both kinds can stand next to each other in the module they are about.
Statements can change; IDs never do, so tests attached to an ID survive rewordings.
Because the prefix is defined in `specs/config.toml`, a domain folder can be renamed or moved without changing IDs.

### Spec blocks

Each spec is a block: a level-2 heading with its ID and its statement, fields, a rationale where one helps and, where an example helps, scenarios.
One spec is one testable statement; the statement is the heading, so a list of the headings reads as the list of requirements.
The rationale says why the spec exists or gives the context it needs; a technical spec always has one, and a removed spec says in it why it was removed.
A spec refers to another one by its ID alone.
Status `planned` means known, as context that shapes the design, but not to be implemented now; `open` means to be implemented, a work order; `implemented` means the code fulfils it; `removed` means no longer valid.
A spec merge request adds or changes specs as `open`, and the merge request that implements them sets them to `implemented`.
Kind `technical` marks a spec about how the product is built or run; a spec without the field is a business spec, which says what the product does for its users.
Verification `test` means an automated test, `lint` a linter rule (usually a prohibition), `review` a human judgment.
Rules that cannot be tested are best phrased as prohibitions, so that a linter can check them.
Field values and scenario lines can continue on lines indented by two spaces.

Example:

```markdown
# Sign-in

## AUTH-003 After 5 failed sign-ins within 15 minutes, the account MUST be locked for 30 minutes.
- Status: open
- Verification: test
- Depends on: AUTH-001

Locking the account slows down guessing passwords.
A user who forgot the password waits for half an hour or resets it (AUTH-001).

### Scenario: Lockout active
- WHEN the account is locked
- THEN the correct password is rejected as well
```

### Validation

The validator is a library without I/O, so the `spec` command, CI and any other program check specs with the same code.
People and models follow rules most of the time, not always; the validator enforces them.
Unlike OpenSpec, which silently ignores badly formatted scenarios, it fails on every deviation.
