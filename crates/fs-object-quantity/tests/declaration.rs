//! The golden declaration row of the kind: a change of the marking, the sight or the AI ceiling turns this red and forces the
//! `VERSION` step of the kind in the same head.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_quantity::QuantityKind;

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_quantity_kind() {
    assert_eq!(
        declaration_of::<QuantityKind>(),
        Declaration::new(Marking::Open, Sight::Owner, AiCeiling::Read)
    );
    assert_eq!(QuantityKind::VERSION, 1);
    assert_eq!(QuantityKind::NAME, "quantity");
}

#[test]
fn the_kind_makes_an_object_from_a_good_text_and_refuses_a_bad_one() {
    assert!(Object::<QuantityKind>::make(id(), "250 GRM").is_ok());
    assert!(Object::<QuantityKind>::make(id(), "250GRM").is_err());
    assert!(Object::<QuantityKind>::make(id(), "").is_err());
}
