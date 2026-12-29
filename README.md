# fs-object-phone-number

The phone number (E.164) as a value kind of the object contract (`fs-core-objects`). The crate brings the kind `Phone`, its value type `PhoneNumber` and its refusal `PhoneProblem`. An object is made only through the contract: `Object::<Phone>::make("+49 30 123456")`. A local number (no `+`) is completed with the region of a language tag the caller hands in (`PhoneNumber::parse_in`), never with a guess.

The kind declares: marking `Sensitive` (masked in `Debug`, plans and errors), sight owner only, no AI access. A weakening is a breaking change of the kind (the golden row in `tests/declaration.rs`).

The crate depends on `fs-core-objects` only (plus the pure parsers `phonenumber` and `oxilangtag`). It is a value kind, not a file format.

AI participation: written with Claude Sonnet 5.5.
