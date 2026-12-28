//! Unit rows (the checker is crate-private): the oracle: the shared accept/refuse cases (`tests/data/cases.toml`, the file `phone` of the kernel's `check-cases`, kept here as data so
//! that the kind crate has no kernel dependency) through this crate: the canonical text and the refusal code word of every case; a case
//! with a locale goes through `parse_in`. (The same rows through the object contract are in `tests/oracle.rs`.)
//!
//! Pattern: Oracle test (shared accept/refuse cases as data).

use crate::PhoneNumber;

struct Case {
    input: String,
    locale: Option<String>,
    accept: bool,
    canonical: Option<String>,
    reason: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = include_str!("../tests/data/cases.toml");
    let table: toml::Table = text.parse().unwrap();
    let get = |t: &toml::Table, k: &str| t.get(k).and_then(|v| v.as_str()).map(str::to_owned);
    table["case"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let c = c.as_table().unwrap();
            Case {
                input: get(c, "input").unwrap(),
                locale: get(c, "locale"),
                accept: get(c, "verdict").unwrap() == "accept",
                canonical: get(c, "canonical"),
                reason: get(c, "reason"),
            }
        })
        .collect()
}

#[test]
fn the_kind_answers_every_shared_case() {
    let all = cases();
    assert!(all.len() >= 19, "the cases are whole: {}", all.len());
    for c in all {
        let got = match &c.locale {
            Some(l) => PhoneNumber::parse_in(&c.input, l),
            None => PhoneNumber::parse(&c.input),
        };
        match got {
            Ok(v) => {
                assert!(c.accept, "accepted but the case refuses: {:?}", c.input);
                assert_eq!(Some(v.as_str()), c.canonical.as_deref(), "{:?}", c.input);
            }
            Err(p) => {
                assert!(
                    !c.accept,
                    "refused ({p}) but the case accepts: {:?}",
                    c.input
                );
                assert_eq!(Some(p.word()), c.reason.as_deref(), "{:?}", c.input);
            }
        }
    }
}

#[test]
fn the_typed_text_is_kept_and_the_stored_form_round_trips() {
    for c in cases()
        .into_iter()
        .filter(|c| c.accept && c.locale.is_none())
    {
        let once = PhoneNumber::parse(&c.input).unwrap();
        assert_eq!(once.typed(), c.input.trim(), "{:?}", c.input);
        let again = PhoneNumber::parse(once.as_str()).unwrap();
        assert_eq!(once, again, "{:?}", c.input);
        assert_eq!(once.as_str(), again.as_str(), "{:?}", c.input);
    }
}

#[test]
fn a_megabyte_of_separators_is_refused_at_once_as_too_long() {
    let spaced = format!("+49{}30123456", " ".repeat(1_000_000));
    assert_eq!(
        PhoneNumber::parse(&spaced).unwrap_err(),
        crate::PhoneProblem::PhoneLength
    );
    assert_eq!(
        PhoneNumber::parse_in(&spaced, "de-DE").unwrap_err(),
        crate::PhoneProblem::PhoneLength
    );
    let padded = format!("{}+49 30 123456", " ".repeat(1_000_000));
    assert_eq!(
        PhoneNumber::parse(&padded).unwrap_err(),
        crate::PhoneProblem::PhoneLength
    );
}

#[test]
fn a_locale_over_the_bound_completes_nothing() {
    let long = format!("de-DE-x-{}", "a".repeat(1_000_000));
    assert_eq!(
        PhoneNumber::parse_in("030 123456", &long).unwrap_err(),
        crate::PhoneProblem::NoCountryCode
    );
}
