//! Pattern: Value kind of the object contract – the commit id as a kind of object (`Commit`), with its value type [`CommitId`], its
//! object format [`ObjectFormat`] and its refusal [`CommitIdProblem`].
//!
//! The object format is part of the value and of its text form: a SHA-1 id is 40 hex digits and written plain, a SHA-256 id is 64 hex
//! digits and written `sha256:<hex>`. The format is never guessed from the length: a plain 64-digit text is refused.
//!
//! The kind declares: an id is public data (open marking, everybody who sees the module's data may see it), and an AI seat may read it.
//! A weakening is a breaking change of the kind: the golden row in `tests/declaration.rs` turns red and forces the `VERSION` step in
//! the same head.
//!
//! The crate depends on `fs-core-objects` only: no other kernel crate.

mod commit_id;
mod kind;
mod problem;

pub use commit_id::{CommitId, ObjectFormat};
pub use kind::Commit;
pub use problem::CommitIdProblem;
