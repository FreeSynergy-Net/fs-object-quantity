//! `QuantityKind`: the kind of object "quantity".
//!
//! Pattern: Template method with a sealed call - the kind brings its check, only the contract (`Object::make`) calls it.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{Quantity, QuantityProblem};

/// The kind of object "quantity". Make one with `Object::<QuantityKind>::make(id, "250 GRM")`.
#[derive(Clone, Copy, Debug)]
pub struct QuantityKind;

impl Declared for QuantityKind {
    const NAME: &'static str = "quantity";
    const VERSION: u32 = 1;
    const MARKING: Marking = Marking::Open;
    const SIGHT: Sight = Sight::Owner;
    const AI_CEILING: AiCeiling = AiCeiling::Read;
}

impl Kind for QuantityKind {
    type Value = Quantity;
    type Problem = QuantityProblem;

    fn check(_token: &CheckToken, raw: &str) -> Result<Quantity, QuantityProblem> {
        Quantity::parse(raw)
    }

    fn text(value: &Quantity) -> String {
        value.to_string()
    }
}
