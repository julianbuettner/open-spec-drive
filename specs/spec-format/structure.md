# Spec files and IDs

## FORMAT-001 Specs MUST be stored as Markdown files under `specs/` in the project repository.
- Status: implemented
- Verification: review

## FORMAT-002 The platform MUST treat the specs on the default branch as valid and changes in open merge requests as pending.
- Status: removed
- Verification: test

Removed because it is about the platform that manages specs, not about their format, and is specified there.

## FORMAT-003 Files with specs MUST be located in a domain folder, directly or in its subfolders of any depth.
- Status: implemented
- Verification: test

### Scenario: File outside a domain folder
- WHEN `specs/shop/auth` is the only domain folder and a spec file is located at `specs/shop/login.md`
- THEN validation fails

### Scenario: Nested subfolders
- WHEN `specs/shop/auth` is a domain folder and a spec file is located at `specs/shop/auth/sign-in/two-factor/codes.md`
- THEN validation passes and the file belongs to that domain

## FORMAT-033 A domain folder MAY be located at any depth below `specs/`, also inside another domain folder.
- Status: implemented
- Verification: test

### Scenario: App, module, domain
- WHEN the config file lists the folder `apps/shop/checkout` with the prefix `PAY`
- THEN the specs in `specs/apps/shop/checkout/payment.md` have IDs such as `PAY-001`

## FORMAT-034 A spec file MUST belong to the domain whose folder is the nearest one above it.
- Status: implemented
- Verification: test

### Scenario: Domain inside a domain
- WHEN `shop` has the prefix `SHOP` and `shop/auth` the prefix `AUTH`
- THEN the specs in `specs/shop/auth/login.md` have the prefix `AUTH`
  and those in `specs/shop/cart.md` the prefix `SHOP`

## FORMAT-004 Folder names and file names without extension under `specs/` MUST consist of lowercase ASCII letters, digits and hyphens.
- Status: implemented
- Verification: test

## FORMAT-005 Every domain MUST be listed in `specs/config.toml` with its ID prefix and the path of its folder below `specs/`, each folder only once.
- Status: implemented
- Verification: test

### Scenario: Entry of a domain
- WHEN the folder `specs/shop/auth` is the domain with the prefix `AUTH`
- THEN the config file has the entry `{ prefix = "AUTH", folder = "shop/auth" }`

## FORMAT-006 Each prefix in `specs/config.toml` MUST be unique and consist of 2 to 8 uppercase ASCII letters.
- Status: implemented
- Verification: test

## FORMAT-007 A spec ID MUST consist of its domain's prefix followed by one or more parts of uppercase ASCII letters and digits, each led by a hyphen, for example `AUTH-003`, `AUTH-LOGIN-003` or `AUTH-003-A`.
- Status: implemented
- Verification: test

### Scenario: Prefix of another domain
- WHEN a spec in the `AUTH` domain has the ID `RT-001`
- THEN validation fails

### Scenario: Own pattern
- WHEN the specs of the `AUTH` domain have the IDs `AUTH-LOGIN-001` and `AUTH-001-A`
- THEN validation passes

### Scenario: Lowercase part
- WHEN a spec has the ID `AUTH-login-1`
- THEN validation fails

## FORMAT-008 Each spec ID MUST occur exactly once across all spec files.
- Status: implemented
- Verification: test

## FORMAT-009 A spec ID MUST NOT be given to another spec, not even after the spec was removed.
- Status: implemented
- Verification: review

## FORMAT-027 Every folder under `specs/`, and `specs/` itself, MUST contain a file `index.md`.
- Status: implemented
- Verification: test

### Scenario: Subfolder without index
- WHEN `specs/shop/auth/sign-in/codes.md` exists and `specs/shop/auth/sign-in/index.md` does not
- THEN validation fails

## FORMAT-028 An `index.md` MUST consist of a level-1 title and a description of at least one paragraph, without spec blocks.
- Status: implemented
- Verification: test

### Scenario: Spec in an index file
- WHEN `specs/shop/auth/index.md` contains the heading `## AUTH-001 Users sign in with a password`
- THEN validation fails

## FORMAT-029 A Markdown file under `specs/` other than `index.md` MUST consist of its level-1 title followed only by spec blocks.
- Status: implemented
- Verification: test

### Scenario: Explanatory text in a spec file
- WHEN `specs/shop/auth/login.md` has a paragraph between its title and its first spec
- THEN validation fails

## FORMAT-030 A folder MUST NOT contain a file and a subfolder of the same name without the extension, such as `login.md` next to `login/`.
- Status: implemented
- Verification: test

## FORMAT-031 A file SHOULD become a subfolder with files of its own once its topic needs a longer description than a section in the index file of its folder.
- Status: implemented
- Verification: review
- Scan: excluded
