//! The accept and refuse rows of the commit id: both formats, upper and lower case, the lengths around 40 and 64, non-hex, spaces,
//! prefixes, and the made object through the contract.

use fs_core_objects::{Object, ObjectId};
use fs_object_commit_id::{Commit, CommitId, CommitIdProblem, ObjectFormat};

const SHA1: &str = "0123456789abcdef0123456789abcdef01234567";
const SHA256: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn id() -> ObjectId {
    ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn a_sha1_id_is_40_hex_digits_written_plain() {
    let parsed = CommitId::parse(SHA1).unwrap();
    assert_eq!(parsed.format(), ObjectFormat::Sha1);
    assert_eq!(parsed.hex(), SHA1);
    assert_eq!(parsed.to_text(), SHA1);
}

#[test]
fn a_sha256_id_is_64_hex_digits_with_its_prefix() {
    let parsed = CommitId::parse(&format!("sha256:{SHA256}")).unwrap();
    assert_eq!(parsed.format(), ObjectFormat::Sha256);
    assert_eq!(parsed.hex(), SHA256);
    assert_eq!(parsed.to_text(), format!("sha256:{SHA256}"));
}

#[test]
fn an_explicit_sha1_prefix_is_accepted_and_the_text_form_drops_it() {
    let parsed = CommitId::parse(&format!("sha1:{SHA1}")).unwrap();
    assert_eq!(parsed.format(), ObjectFormat::Sha1);
    assert_eq!(parsed.to_text(), SHA1);
}

#[test]
fn upper_case_is_accepted_and_stored_lower_case() {
    let upper = CommitId::parse(&SHA1.to_uppercase()).unwrap();
    assert_eq!(upper.hex(), SHA1);
    assert_eq!(upper, CommitId::parse(SHA1).unwrap());
    let upper256 = CommitId::parse(&format!("sha256:{}", SHA256.to_uppercase())).unwrap();
    assert_eq!(upper256.hex(), SHA256);
}

#[test]
fn the_same_digits_in_two_formats_are_two_values() {
    let sha1 = CommitId::parse(SHA1).unwrap();
    let sha1_again = CommitId::parse(&format!("sha1:{SHA1}")).unwrap();
    assert_eq!(sha1, sha1_again);
    assert_ne!(
        CommitId::parse(SHA1).unwrap().format(),
        CommitId::parse(&format!("sha256:{SHA256}"))
            .unwrap()
            .format()
    );
}

#[test]
fn the_format_is_never_guessed_from_the_length() {
    assert_eq!(CommitId::parse(SHA256), Err(CommitIdProblem::FormatMissing));
    assert_eq!(
        CommitId::parse(&format!("sha1:{SHA256}")),
        Err(CommitIdProblem::WrongLength)
    );
    assert_eq!(
        CommitId::parse(&format!("sha256:{SHA1}")),
        Err(CommitIdProblem::WrongLength)
    );
}

#[test]
fn the_lengths_around_the_two_formats_are_refused() {
    for length in [0usize, 1, 7, 39, 41, 63, 65] {
        let text = "a".repeat(length);
        let expected = if length == 0 {
            CommitIdProblem::Empty
        } else {
            CommitIdProblem::WrongLength
        };
        assert_eq!(CommitId::parse(&text), Err(expected), "length {length}");
    }
    assert_eq!(
        CommitId::parse(&format!("sha256:{}", "a".repeat(63))),
        Err(CommitIdProblem::WrongLength)
    );
    assert_eq!(
        CommitId::parse(&format!("sha256:{}", "a".repeat(65))),
        Err(CommitIdProblem::WrongLength)
    );
}

#[test]
fn text_that_is_not_hex_or_has_spaces_is_refused() {
    let with_g = format!("{}g", &SHA1[..39]);
    assert_eq!(CommitId::parse(&with_g), Err(CommitIdProblem::NotHex));
    assert_eq!(CommitId::parse("HEAD"), Err(CommitIdProblem::NotHex));
    assert_eq!(
        CommitId::parse(&format!(" {SHA1}")),
        Err(CommitIdProblem::NotHex)
    );
    assert_eq!(
        CommitId::parse(&format!("{SHA1} ")),
        Err(CommitIdProblem::NotHex)
    );
    assert_eq!(
        CommitId::parse(&format!("{SHA1}\n")),
        Err(CommitIdProblem::NotHex)
    );
}

#[test]
fn an_unknown_prefix_and_an_overlong_text_are_refused() {
    assert_eq!(
        CommitId::parse(&format!("md5:{SHA1}")),
        Err(CommitIdProblem::UnknownFormat)
    );
    assert_eq!(
        CommitId::parse(&format!("SHA256:{SHA256}")),
        Err(CommitIdProblem::UnknownFormat)
    );
    assert_eq!(
        CommitId::parse(&"a".repeat(1000)),
        Err(CommitIdProblem::TooLong)
    );
}

#[test]
fn the_contract_makes_an_object_of_a_valid_id_only() {
    let made = Object::<Commit>::make(id(), SHA1).expect("a commit id");
    assert_eq!(made.object.value().to_text(), SHA1);
    assert!(Object::<Commit>::make(id(), "abc123").is_err());
}
