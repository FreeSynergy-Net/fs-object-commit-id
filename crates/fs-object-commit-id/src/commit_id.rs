//! `CommitId`: the id of a commit of a version-control repository, with its object format.
//!
//! Pattern: Value object – the format is part of the value. Text form: a SHA-1 id is its 40 lower-case hex digits; a SHA-256 id is
//! `sha256:` and its 64 lower-case hex digits. The prefixes `sha1:` and `sha256:` are accepted when typed, upper case hex is stored
//! lower case, and nothing else is accepted: no spaces around it, no abbreviated id, no name like `HEAD`. A text of 64 digits
//! without a prefix is refused (`FormatMissing`): the format is never guessed from the length.

use crate::CommitIdProblem;

/// How the repository hashes its objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ObjectFormat {
    /// SHA-1: 40 hex digits (the classic git format).
    Sha1,
    /// SHA-256: 64 hex digits (git's SHA-256 repositories).
    Sha256,
}

impl ObjectFormat {
    /// The number of hex digits of an id of this format.
    #[must_use]
    pub fn digits(self) -> usize {
        match self {
            Self::Sha1 => 40,
            Self::Sha256 => 64,
        }
    }

    /// The word of the format (`sha1`, `sha256`).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Sha1 => "sha1",
            Self::Sha256 => "sha256",
        }
    }
}

/// A commit id: an object format and its hex digits, lower case.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CommitId {
    format: ObjectFormat,
    hex: String,
}

/// The longest raw text that is looked at: `sha256:` and 64 digits are 71 characters; a little more is still told apart as a wrong
/// length, a longer text is `TooLong` without being scanned.
const RAW_LIMIT: usize = 128;

impl CommitId {
    /// Check typed text. Only the contract (`Object::make`) reaches this for a made object; the function is public so a caller can
    /// check text before it makes an object.
    ///
    /// # Errors
    /// The first rule the text breaks (see [`CommitIdProblem`]).
    pub fn parse(raw: &str) -> Result<Self, CommitIdProblem> {
        if raw.is_empty() {
            return Err(CommitIdProblem::Empty);
        }
        if raw.len() > RAW_LIMIT {
            return Err(CommitIdProblem::TooLong);
        }
        let (format, digits, explicit) = match raw.split_once(':') {
            None => (ObjectFormat::Sha1, raw, false),
            Some((prefix, rest)) => match prefix {
                "sha1" => (ObjectFormat::Sha1, rest, true),
                "sha256" => (ObjectFormat::Sha256, rest, true),
                _ => return Err(CommitIdProblem::UnknownFormat),
            },
        };
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(CommitIdProblem::NotHex);
        }
        if !explicit && digits.len() == ObjectFormat::Sha256.digits() {
            return Err(CommitIdProblem::FormatMissing);
        }
        if digits.len() != format.digits() {
            return Err(CommitIdProblem::WrongLength);
        }
        Ok(Self {
            format,
            hex: digits.to_ascii_lowercase(),
        })
    }

    /// The object format.
    #[must_use]
    pub fn format(&self) -> ObjectFormat {
        self.format
    }

    /// The hex digits, lower case (without any prefix).
    #[must_use]
    pub fn hex(&self) -> &str {
        &self.hex
    }

    /// The canonical text: the plain digits for SHA-1, `sha256:` and the digits for SHA-256. Searching by exact id compares this.
    #[must_use]
    pub fn to_text(&self) -> String {
        match self.format {
            ObjectFormat::Sha1 => self.hex.clone(),
            ObjectFormat::Sha256 => format!("sha256:{}", self.hex),
        }
    }
}
