//! The display form and the `tel:` link of a number (RFC 3966).
//!
//! Pattern: Value object method – both come from the checked value only, never from raw input. The link is the global number
//! (`tel:+<digits>`, no separator), the display form is the international grouping of the country rules when they know the number.

use phonenumber::Mode;

use crate::PhoneNumber;

impl PhoneNumber {
    /// The `tel:` link for this number (RFC 3966, global number form): `tel:` + the plain `+<digits>`.
    #[must_use]
    pub fn tel(&self) -> String {
        format!("tel:{}", self.as_str())
    }

    /// The form to show: the international grouping (`+49 30 123456`) when the country rules know the number, else the plain `+<digits>`.
    /// The text as typed stays available through `typed`.
    #[must_use]
    pub fn display(&self) -> String {
        phonenumber::parse(None, self.as_str())
            .ok()
            .filter(phonenumber::PhoneNumber::is_valid)
            .map_or_else(
                || self.as_str().to_string(),
                |number| number.format().mode(Mode::International).to_string(),
            )
    }
}
