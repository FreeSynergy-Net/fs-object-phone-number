//! `PhoneProblem`: why typed text is not a phone number.
//!
//! Pattern: Value object – a plain code. The code words are the names of the variants (the shared cases name them).
//! No `Deserialize`: it is not a stored form.

/// Why typed text is not a phone number; the first rule it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PhoneProblem {
    /// Nothing typed.
    Empty,
    /// No country code (no `+`, or a number that cannot be completed in the locale).
    NoCountryCode,
    /// A character that may not stand in a number.
    PhoneCharacter,
    /// Fewer than 7 or more than 15 digits.
    PhoneLength,
}

impl PhoneProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Empty => "Empty",
            Self::NoCountryCode => "NoCountryCode",
            Self::PhoneCharacter => "PhoneCharacter",
            Self::PhoneLength => "PhoneLength",
        }
    }
}

impl std::fmt::Display for PhoneProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for PhoneProblem {}
