//! `Commit`: the kind of object "commit id".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{CommitId, CommitIdProblem};

/// The kind of object "commit id". Make one with `Object::<Commit>::make(id, "0123…")`.
#[derive(Clone, Copy, Debug)]
pub struct Commit;

impl Declared for Commit {
    const NAME: &'static str = "commit-id";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Everyone;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for Commit {
    type Value = CommitId;
    type Problem = CommitIdProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<CommitId, CommitIdProblem> {
        CommitId::parse(raw)
    }

    fn text(value: &CommitId) -> String {
        value.to_text()
    }
}
