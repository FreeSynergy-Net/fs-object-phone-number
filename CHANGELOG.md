# Changelog

Version = tag.

## Unreleased

- Added (AI-assisted by Claude Sonnet 5.5): `PhoneNumber::tel()` and `PhoneNumber::display()`: the `tel:` link (RFC 3966, global number) and the international display form of a checked number, rows in `tests/link.rs`.

## 0.1.0

- Added (AI-written, Claude Sonnet 5.5): the value kind `Phone` of the object contract (`fs-core-objects` 0.11.0): the check of the E.164 phone number, the value type `PhoneNumber` (plain `+<digits>` and the typed text) and the refusal `PhoneProblem`; `complete_in(typed, locale)` completes a local number with the region of a language tag text given by the caller and returns the E.164 text (the caller makes the object from it). Declared: marking `Sensitive`, sight owner only, AI ceiling Read with the owner's consent per record (the effective declaration stays none until the host read check); the golden declaration row pins it.
- The shared accept and refuse cases are kept as data (`tests/data/cases.toml`, the file `phone` of the kernel's `check-cases`), so the crate has no kernel dependency.
- The value type has a masked `Debug` (`{:?}` holds no part of the number and no length); its checker (`parse`) is crate-private, so the only public way in is the contract (`Object::<Phone>::make`); a text over 64 bytes is refused as `PhoneLength` before any work (a megabyte of separators around 13 digits is no longer kept).
