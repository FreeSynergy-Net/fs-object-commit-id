# Open work – fs-object-commit-id

- [ ] 29.12. The land head needs the indexed `fs-core-objects` 0.11.0 (now only a CI patch by rev), the registry lock and no patch; the per-crate CI; the line for this crate in the crate-sources of the Repository (owner of that file); no owner pin and no security list line: a public data kind is not on the security list.
- [ ] 29.12. The four CI callers (check, release, semver, windows) are copied from `fs-object-email-address` and moved to the tool pins of `fs-core-objects` (tool 20f5a8d9, release signer d31aa75d): move all of them to ONE current tool sha in the pin round before the first push.
- [x] 29.12. The repo name is new (`fs-object-commit-id`): the org repo is made by its owner (a GitHub step); the first push waits for it. Done 30.12.: the org repo exists and the branch is pushed.
- [ ] 29.12. Decision to confirm with the security reader: marking `Open`, sight `Everyone`, AI ceiling `Read` (public data); the first user is the release and pin kinds of the repositories module and the review-row head.
- [ ] 29.12. A search by exact id compares `CommitId::to_text()` (canonical text); the sheet and the store column that carry the value are the consumer's step (a text column with the canonical text).
