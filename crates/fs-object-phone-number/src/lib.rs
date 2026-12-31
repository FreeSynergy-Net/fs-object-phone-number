//! Pattern: Value kind of the object contract – the phone number (E.164) as a kind of object (`Phone`), with its value type
//! [`PhoneNumber`] and its refusal [`PhoneProblem`].
//!
//! The kind declares what the contract enforces: a phone number is personal contact data, so it is `Sensitive` (a masked `Debug`,
//! plans and errors), seen by the owner only (the person's own choice per field widens it in a composite, never a const here) and
//! closed to an AI seat. A weakening is a breaking change of the kind: the golden row in `tests/declaration.rs` turns red and forces
//! the `VERSION` step in the same head.
//!
//! The crate depends on `fs-object` only: no other kernel crate. A local number is completed with a region only through
//! [`complete_in`], which returns the E.164 text (the caller passes it to `Object::<Phone>::make`); its locale is a language tag text given
//! by the caller. No bare value exists outside the contract: `parse` is crate-private.

mod kind;
mod link;
mod phone;
mod problem;

#[cfg(test)]
mod oracle_tests;

pub use kind::Phone;
pub use phone::{PhoneNumber, complete_in};
pub use problem::PhoneProblem;
