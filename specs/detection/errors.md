# Errors

## DETECT-022 A source file that cannot be parsed MUST give an error with its file, the line of the syntax error if the parser names one, and a message, instead of any of its tests.
- Status: implemented
- Verification: test

Tests detected in a part of a broken file would let the specs of the other tests look uncovered without a reason; the error says why.

## DETECT-023 A lint config that is no valid TOML or has entries of the wrong shape MUST give an error with its file, the line of the problem if known, and a message, instead of any of its lint rules.
- Status: implemented
- Verification: test

## DETECT-024 An error MUST tell whether a source file could not be parsed or a lint config could not be read, and the language of the file.
- Status: implemented
- Verification: test

The crate `spec-core` reports each kind and language under a rule of its own: an unparsable source as a warning, an unreadable lint config as an error.

## DETECT-025 A file that cannot be parsed MUST NOT stop the detection of the tests in the other files of a call.
- Status: implemented
- Verification: test
- Depends on: DETECT-004, DETECT-022
