//! The golden declaration row of the kind: a weakening (a lower marking, a wider sight, a higher ceiling) turns this red and forces the
//! `VERSION` step of the kind in the same head. Plus the masking the contract promises for a sensitive kind.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_phone_number::Phone;

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_phone_kind() {
    // the kind asks for Read (the owner's consent per record, default no); `declaration_of` stays None until the host
    // read check exists, because fs-object forces None for every masked kind (decision of the security readers).
    assert_eq!(Phone::AI_CEILING, AiCeiling::Read);
    assert_eq!(
        declaration_of::<Phone>(),
        Declaration::new(Marking::Sensitive, Sight::Owner, AiCeiling::None)
    );
    assert_eq!(Phone::VERSION, 1);
    assert_eq!(Phone::NAME, "phone-number");
}

#[test]
fn a_sensitive_number_is_masked_in_debug() {
    let planned = Object::<Phone>::make(id(), "+49 30 123456").expect("a number");
    let shown = format!("{:?} {:?}", planned.object, planned);
    assert!(!shown.contains("123456"), "{shown}");
}

/// The value type is reachable from any made object (`Kind::Value`): its own `Debug` holds no part of the input and no length.
#[test]
fn the_value_type_masks_its_own_debug() {
    let planned = Object::<Phone>::make(id(), "+49 30 123456").expect("a number");
    let value = planned.object.value();
    let shown = format!("{value:?} {value:#?}");
    assert!(
        !shown.contains("123456") && !shown.contains("49"),
        "{shown}"
    );
    assert_eq!(format!("{value:?}"), "PhoneNumber(***)");
}
