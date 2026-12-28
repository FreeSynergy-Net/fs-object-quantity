//! Rows of the quantity: an amount and the unit it is counted in, parsed and written.

use fs_object_amount::{Amount, AmountProblem};
use fs_object_quantity::{Quantity, QuantityProblem};
use fs_object_unit::{UnitProblem, UnitRef};

fn amount(text: &str) -> Amount {
    Amount::parse(text).unwrap()
}

#[test]
fn a_quantity_is_an_amount_and_a_unit_with_one_space() {
    let q = Quantity::parse("250 GRM").unwrap();
    assert_eq!(q.amount(), amount("250"));
    assert_eq!(q.unit().as_str(), "GRM");
    assert_eq!(q.to_string(), "250 GRM");
    assert_eq!("2 C62".parse::<Quantity>().unwrap().to_string(), "2 C62");
    assert_eq!(
        Quantity::new(amount("1.50"), UnitRef::parse("LTR").unwrap()).to_string(),
        "1.50 LTR"
    );
}

#[test]
fn a_quantity_refuses_a_bad_spelling() {
    assert_eq!(Quantity::parse(""), Err(QuantityProblem::Empty));
    for bad in [
        "250",
        "250GRM",
        "250  GRM",
        " 250 GRM",
        "250 GRM ",
        "250 GRM x",
    ] {
        assert!(Quantity::parse(bad).is_err(), "{bad:?}");
    }
    assert_eq!(
        Quantity::parse("250 grm"),
        Err(QuantityProblem::Unit(UnitProblem::Character))
    );
    assert_eq!(
        Quantity::parse("x GRM"),
        Err(QuantityProblem::Amount(AmountProblem::Character))
    );
}

#[test]
fn a_quantity_equals_by_number_and_the_same_unit_and_never_converts() {
    assert_eq!(
        Quantity::parse("1.5 KGM").unwrap(),
        Quantity::parse("1.50 KGM").unwrap()
    );
    assert_ne!(
        Quantity::parse("500 GRM").unwrap(),
        Quantity::parse("0.5 KGM").unwrap()
    );
}
