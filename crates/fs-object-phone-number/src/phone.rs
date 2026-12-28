//! `PhoneNumber`: E.164, typed with the usual separators.
//!
//! Pattern: Value object – `+`, country code and number, 7 to 15 digits in all. Spaces, hyphens, dots, slashes and brackets may separate
//! what is typed; the stored text (`as_str`) is the plain `+<digits>`, `typed` the text as the person wrote it. No country is guessed for
//! a number without `+`: [`PhoneNumber::parse`] refuses it, and [`PhoneNumber::parse_in`] completes it only with the region of a locale
//! the CALLER hands in. The country rules are the crate `phonenumber` (libphonenumber), used only here. The shared cases
//! (`tests/data/cases.toml`) pin every accept and refuse.

use oxilangtag::LanguageTag;
use phonenumber::{Mode, country};

use crate::PhoneProblem;

/// What may separate the digits of a typed number.
const SEPARATORS: &str = " -./()";

/// A valid international phone number. Two are equal when their plain forms are, however they were written.
#[derive(Clone)]
pub struct PhoneNumber {
    plain: String,
    typed: String,
}

/// Masked: a number is personal data, so `{:?}` shows the kind and a fixed mask, never a part of the number or its length.
impl std::fmt::Debug for PhoneNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PhoneNumber(***)")
    }
}

impl PartialEq for PhoneNumber {
    fn eq(&self, other: &Self) -> bool {
        self.plain == other.plain
    }
}

impl Eq for PhoneNumber {}

impl std::hash::Hash for PhoneNumber {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.plain.hash(state);
    }
}

/// The region of a language tag (`de-DE` -> Germany); a tag without a region, or one that does not parse, has none.
fn region_of(locale: &str) -> Option<country::Id> {
    // a language tag is short; the bound comes before the parser runs
    if locale.len() > LOCALE_LIMIT {
        return None;
    }
    let tag = LanguageTag::parse_and_normalize(locale).ok()?;
    tag.region().and_then(|r| r.parse().ok())
}

/// The longest raw text (before trimming) that is looked at: an E.164 number has at most 15 digits; the rest is room for separators.
const RAW_LIMIT: usize = 64;

/// The longest language tag text that is looked at (`de-DE`, `zh-Hant-TW-u-nu-hanidec` are far below).
const LOCALE_LIMIT: usize = 64;

/// A local number (no `+`) completed with the region of the language tag `locale` (`de-DE`), as the E.164 TEXT `+<digits>`. The caller
/// hands the text to `Object::<Phone>::make`: no bare value exists outside the contract. The default region comes from the caller (the
/// person's profile or locale), never from this crate. A number with `+` is returned as `parse` reads it.
///
/// # Errors
/// The first rule the text breaks; [`PhoneProblem::NoCountryCode`] when a local number cannot be completed.
pub fn complete_in(typed: &str, locale: &str) -> Result<String, PhoneProblem> {
    PhoneNumber::parse_in(typed, locale).map(|number| number.as_str().to_owned())
}

impl PhoneNumber {
    /// From what was typed; a number without `+` is refused. Crate-private: a value comes into the world only through the contract
    /// (`Object::<Phone>::make`), never bare.
    ///
    /// # Errors
    /// The first rule the text breaks; a text over 64 bytes is `PhoneLength` before any other work.
    pub(crate) fn parse(typed: &str) -> Result<Self, PhoneProblem> {
        // bound the work first: separators are free, so without a cap a megabyte of spaces around 13 digits would be accepted and kept
        if typed.len() > RAW_LIMIT {
            return Err(PhoneProblem::PhoneLength);
        }
        let typed = typed.trim();
        if typed.is_empty() {
            return Err(PhoneProblem::Empty);
        }
        let Some(rest) = typed.strip_prefix('+') else {
            return Err(PhoneProblem::NoCountryCode);
        };
        let mut digits = String::new();
        for c in rest.chars() {
            if c.is_ascii_digit() {
                digits.push(c);
            } else if !SEPARATORS.contains(c) {
                return Err(PhoneProblem::PhoneCharacter);
            }
        }
        if digits.is_empty() || digits.starts_with('0') {
            return Err(PhoneProblem::NoCountryCode);
        }
        if !(7..=15).contains(&digits.len()) {
            return Err(PhoneProblem::PhoneLength);
        }
        Ok(Self {
            plain: format!("+{digits}"),
            typed: typed.to_string(),
        })
    }

    /// Like [`PhoneNumber::parse`], but a number without `+` is read as a local number of the region of the language tag `locale` (`de-DE`). The default region
    /// comes from the caller (the person's profile or locale), never from this crate. A number with `+` does not use it.
    ///
    /// # Errors
    /// The first rule the text breaks; [`PhoneProblem::NoCountryCode`] when a local number cannot be completed.
    pub(crate) fn parse_in(typed: &str, locale: &str) -> Result<Self, PhoneProblem> {
        if typed.len() > RAW_LIMIT {
            return Err(PhoneProblem::PhoneLength);
        }
        let typed = typed.trim();
        if typed.is_empty() || typed.starts_with('+') {
            return Self::parse(typed);
        }
        if typed
            .chars()
            .any(|c| !c.is_ascii_digit() && !SEPARATORS.contains(c))
        {
            return Err(PhoneProblem::PhoneCharacter);
        }
        let region = region_of(locale).ok_or(PhoneProblem::NoCountryCode)?;
        let number = phonenumber::parse(Some(region), typed)
            .ok()
            .filter(phonenumber::PhoneNumber::is_valid)
            .ok_or(PhoneProblem::NoCountryCode)?;
        let mut value = Self::parse(&number.format().mode(Mode::E164).to_string())?;
        value.typed = typed.to_string();
        Ok(value)
    }

    /// The text as it was typed, separators included.
    #[must_use]
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// The canonical text: `+<digits>`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.plain
    }
}
