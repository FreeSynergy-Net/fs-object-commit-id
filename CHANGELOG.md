# Changelog

Version = tag.

## 0.1.0-proof.1

- Proof release (AI help, Claude Sonnet 5.5): the first pre-release `0.1.0-proof.1` proves the release tool end to end on the test index; the real `0.1.0` follows with the same text in its own section.
- Pre-release (AI help, Claude Sonnet 5.5): Working version, only lightly tested, may change.
- Added (AI help, Claude Sonnet 5.5): the value kind `Commit` (name `commit-id`) of the object contract (`fs-core-objects` 0.11.0): the value type `CommitId` with its object format `ObjectFormat` (`Sha1`, `Sha256`) and its refusal `CommitIdProblem` (`Empty`, `TooLong`, `UnknownFormat`, `NotHex`, `WrongLength`, `FormatMissing`).
- The object format is part of the value and of its text form: a SHA-1 id is 40 hex digits written plain, a SHA-256 id is 64 hex digits written `sha256:<hex>` (the prefixes `sha1:` and `sha256:` are accepted when typed). The format is never guessed from the length: 64 digits without a prefix are refused (`FormatMissing`). Upper case hex is accepted and stored lower case; no spaces, no abbreviated id, no name like `HEAD`.
- Declaration: open marking, sight `Everyone`, AI ceiling `Read` (a commit id is public data). A weakening is a breaking change of the kind (golden row `tests/declaration.rs`). Rows: both formats, upper and lower case, the lengths 0, 1, 7, 39, 41, 63, 65, non-hex, spaces and a newline, unknown prefixes, an overlong text, and the made object through the contract.
