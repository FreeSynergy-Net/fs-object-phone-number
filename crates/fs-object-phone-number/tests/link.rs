//! Rows of the display form and the `tel:` link (RFC 3966): both come from the checked value, so a refused text has none.

use fs_core_objects::{Object, ObjectId};
use fs_object_phone_number::Phone;

fn id() -> ObjectId {
    ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

fn number(text: &str) -> fs_object_phone_number::PhoneNumber {
    Object::<Phone>::make(id(), text)
        .expect("a valid number")
        .object
        .value()
        .clone()
}

#[test]
fn the_link_is_the_global_number_without_separators() {
    assert_eq!(number("+49 30 123456").tel(), "tel:+4930123456");
    assert_eq!(number("+1 (415) 555-2671").tel(), "tel:+14155552671");
}

#[test]
fn the_display_form_groups_a_known_number_internationally() {
    assert_eq!(number("+14155552671").display(), "+1 415-555-2671");
}

#[test]
fn a_number_the_country_rules_do_not_know_shows_plain() {
    assert_eq!(number("+999 1234567").display(), "+9991234567");
}
