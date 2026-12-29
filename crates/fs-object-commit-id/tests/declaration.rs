//! The golden declaration row of the kind: a weakening (a lower marking, a narrower or wider sight, a higher ceiling) turns this red and
//! forces the `VERSION` step of the kind in the same head.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Sight, declaration_of};
use fs_object_commit_id::Commit;

#[test]
fn the_golden_declaration_row_of_the_commit_id_kind() {
    assert_eq!(
        declaration_of::<Commit>(),
        Declaration::new(Marking::Open, Sight::Everyone, AiCeiling::Read)
    );
    assert_eq!(Commit::VERSION, 1);
    assert_eq!(Commit::NAME, "commit-id");
}
