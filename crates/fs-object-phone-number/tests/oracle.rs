//! The oracle: the shared accept/refuse cases (`tests/data/cases.toml`, the file `phone` of the kernel's `check-cases`, kept here as data so
//! that the kind crate has no kernel dependency) through the object contract, the only public way in: the canonical text of every accepted case, a refusal for every refused case; a
//! case with a locale goes through `complete_in` first. (The refusal code words are checked by the unit rows of the crate; a masked kind
//! hides them here.)

use fs_core_objects::Object;
use fs_object_phone_number::{Phone, complete_in};

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

struct Case {
    input: String,
    locale: Option<String>,
    accept: bool,
    canonical: Option<String>,
}

fn cases() -> Vec<Case> {
    let text = include_str!("data/cases.toml");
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
            }
        })
        .collect()
}

#[test]
fn the_contract_makes_an_object_of_every_accepted_case_without_a_locale_and_refuses_the_rest() {
    for c in cases().into_iter().filter(|c| c.locale.is_none()) {
        match (Object::<Phone>::make(id(), &c.input), c.accept) {
            (Ok(planned), true) => assert_eq!(
                Some(planned.object.text().as_str()),
                c.canonical.as_deref(),
                "{:?}",
                c.input
            ),
            (Err(_), false) => {}
            (Ok(_), false) => panic!(
                "the contract made an object of a refused case: {:?}",
                c.input
            ),
            (Err(e), true) => panic!("the contract refused an accepted case {:?}: {e:?}", c.input),
        }
    }
}

#[test]
fn a_case_with_a_locale_is_completed_to_text_and_then_made() {
    for c in cases().into_iter().filter(|c| c.locale.is_some()) {
        let text = complete_in(&c.input, c.locale.as_deref().unwrap());
        match (text, c.accept) {
            (Ok(text), true) => {
                let planned =
                    Object::<Phone>::make(id(), &text).expect("the completed text is a number");
                assert_eq!(
                    Some(planned.object.text().as_str()),
                    c.canonical.as_deref(),
                    "{:?}",
                    c.input
                );
            }
            (Err(_), false) => {}
            (text, accept) => panic!("{:?}: completion {text:?}, case accepts: {accept}", c.input),
        }
    }
}

#[test]
fn the_stored_form_round_trips() {
    for c in cases()
        .into_iter()
        .filter(|c| c.accept && c.locale.is_none())
    {
        let once = Object::<Phone>::make(id(), &c.input).unwrap().object;
        let again = Object::<Phone>::make(id(), &once.text()).unwrap().object;
        assert_eq!(once.text(), again.text(), "{:?}", c.input);
        assert_eq!(once.value(), again.value(), "{:?}", c.input);
    }
}

#[test]
fn a_megabyte_of_separators_is_refused_by_the_contract() {
    let spaced = format!("+49{}30123456", " ".repeat(1_000_000));
    assert!(Object::<Phone>::make(id(), &spaced).is_err());
}
