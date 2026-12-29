# fs-object-commit-id

The commit id of a version-control repository as a value kind of the object contract (`fs-core-objects`). The crate brings the kind `Commit`, its value type `CommitId`, its object format `ObjectFormat` (`Sha1`, `Sha256`) and its refusal `CommitIdProblem`. An object is made only through the contract: `Object::<Commit>::make(id, "0123456789abcdef0123456789abcdef01234567")`.

The object format is part of the value: a SHA-1 id is 40 hex digits (written plain), a SHA-256 id is 64 hex digits (written `sha256:<hex>`). The format is never guessed from the length. Upper case is accepted and stored lower case; abbreviated ids and names like `HEAD` are refused.

The kind declares: open marking, sight `Everyone`, AI ceiling `Read`. The crate depends on `fs-core-objects` only. It is a value kind, not a file format.

AI participation: written with Claude Sonnet 5.5.
