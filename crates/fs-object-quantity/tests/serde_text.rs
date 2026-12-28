//! The optional serde forms of the amount, the unit code and the quantity: the text the type writes, read back through its parser.
//!
//! Pattern: Conformance rows.
#![cfg(feature = "serde")]

use fs_object_amount::Amount;
use fs_object_quantity::Quantity;
use fs_object_unit::UnitRef;

#[test]
fn the_measures_are_their_text_in_json() {
    let amount = Amount::parse("1.50").unwrap();
    assert_eq!(serde_json::to_string(&amount).unwrap(), "\"1.50\"");
    assert_eq!(serde_json::from_str::<Amount>("\"1.50\"").unwrap(), amount);
    let unit = UnitRef::parse("GRM").unwrap();
    assert_eq!(serde_json::to_string(&unit).unwrap(), "\"GRM\"");
    assert_eq!(serde_json::from_str::<UnitRef>("\"GRM\"").unwrap(), unit);
    let quantity = Quantity::parse("250 GRM").unwrap();
    assert_eq!(serde_json::to_string(&quantity).unwrap(), "\"250 GRM\"");
    assert_eq!(
        serde_json::from_str::<Quantity>("\"250 GRM\"").unwrap(),
        quantity
    );
}

#[test]
fn what_the_parser_refuses_the_reader_refuses_with_the_word_of_the_fault() {
    let text = |json: &str| {
        serde_json::from_str::<Amount>(json)
            .err()
            .unwrap()
            .to_string()
    };
    assert!(text("\"01\"").contains("amount-character"));
    assert!(text("\"\"").contains("amount-empty"));
    assert!(serde_json::from_str::<Amount>("1.5").is_err());
    assert!(serde_json::from_str::<UnitRef>("\"kgm\"").is_err());
    assert!(serde_json::from_str::<Quantity>("\"250GRM\"").is_err());
    assert!(serde_json::from_str::<Quantity>("{\"amount\":\"1\"}").is_err());
}
