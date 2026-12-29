//! `Phone`: the kind of object "phone number".
//!
//! Pattern: Template method with a sealed call – the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{PhoneNumber, PhoneProblem};

/// The kind of object "phone number" (E.164). Make one with `Object::<Phone>::make("+49 30 123456")`.
#[derive(Clone, Copy, Debug)]
pub struct Phone;

impl Declared for Phone {
    const NAME: &'static str = "phone-number";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Sensitive;
    const SIGHT: Sight = Sight::Owner;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for Phone {
    type Value = PhoneNumber;
    type Problem = PhoneProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<PhoneNumber, PhoneProblem> {
        PhoneNumber::parse(raw)
    }

    fn text(value: &PhoneNumber) -> String {
        value.as_str().to_owned()
    }
}
