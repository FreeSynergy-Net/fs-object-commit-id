//! `CommitIdProblem`: why typed text is not a commit id.
//!
//! Pattern: Value object – a plain code, compared by value. The code words are the names of the variants.
//! No `Deserialize`: it is not a stored form.

/// Why typed text is not a commit id; the first rule it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CommitIdProblem {
    /// Nothing typed.
    Empty,
    /// The text is longer than any commit id with its prefix can be.
    TooLong,
    /// A prefix other than `sha1:` or `sha256:`.
    UnknownFormat,
    /// A character that is not a hex digit (this includes spaces and abbreviations like `HEAD`).
    NotHex,
    /// The wrong number of hex digits for the format (40 for sha1, 64 for sha256), also an abbreviated id.
    WrongLength,
    /// 64 hex digits without the prefix `sha256:`: the format is never guessed from the length.
    FormatMissing,
}

impl CommitIdProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::TooLong => "TooLong",
            Self::UnknownFormat => "UnknownFormat",
            Self::NotHex => "NotHex",
            Self::WrongLength => "WrongLength",
            Self::FormatMissing => "FormatMissing",
        }
    }
}

impl std::fmt::Display for CommitIdProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for CommitIdProblem {}
