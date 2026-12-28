//! Rows of the exact conversion, comparison and sum of quantities over the catalog of units.

use std::cmp::Ordering;

use fs_object_quantity::Quantity;
use fs_object_unit::{Catalog, CatalogProblem, UnitRef};

fn q(text: &str) -> Quantity {
    Quantity::parse(text).unwrap()
}

fn unit(code: &str) -> UnitRef {
    UnitRef::parse(code).unwrap()
}

fn catalog() -> Catalog {
    Catalog::standard()
}

#[test]
fn a_conversion_keeps_the_fewest_exact_digits() {
    let c = catalog();
    assert_eq!(
        q("500 GRM")
            .convert(&c, &unit("KGM"), 3)
            .unwrap()
            .to_string(),
        "0.5 KGM"
    );
    assert_eq!(
        q("1 KGM").convert(&c, &unit("GRM"), 3).unwrap().to_string(),
        "1000 GRM"
    );
    assert_eq!(
        q("1 LBR").convert(&c, &unit("GRM"), 3).unwrap().to_string(),
        "453.59237 GRM"
    );
    assert_eq!(
        q("1 INH").convert(&c, &unit("CMT"), 3).unwrap().to_string(),
        "2.54 CMT"
    );
    assert_eq!(
        q("1 LBR").convert(&c, &unit("ONZ"), 3).unwrap().to_string(),
        "16 ONZ"
    );
}

#[test]
fn a_result_that_does_not_end_is_rounded_at_the_places() {
    let c = catalog();
    assert_eq!(
        q("1 KMH").convert(&c, &unit("MTS"), 3).unwrap().to_string(),
        "0.278 MTS"
    );
    assert_eq!(
        q("1 KMH").convert(&c, &unit("MTS"), 0).unwrap().to_string(),
        "0 MTS"
    );
    let eighths = Catalog::parse(
        "[[unit]]\ncode=\"AA\"\ndimension=\"x\"\nname=\"a\"\nsymbol=\"a\"\nfactor=\"1\"\n\
         [[unit]]\ncode=\"BB\"\ndimension=\"x\"\nname=\"b\"\nsymbol=\"b\"\nfactor=\"3\"\n",
    )
    .unwrap();
    assert_eq!(
        q("1 AA")
            .convert(&eighths, &unit("BB"), 2)
            .unwrap()
            .to_string(),
        "0.33 BB"
    );
    assert_eq!(
        q("2 AA")
            .convert(&eighths, &unit("BB"), 2)
            .unwrap()
            .to_string(),
        "0.67 BB"
    );
    assert_eq!(
        q("-1 AA")
            .convert(&eighths, &unit("BB"), 2)
            .unwrap()
            .to_string(),
        "-0.33 BB"
    );
}

#[test]
fn quantities_of_one_dimension_compare_exactly_across_units() {
    let c = catalog();
    assert_eq!(q("500 GRM").compare(&q("0.5 KGM"), &c), Ok(Ordering::Equal));
    assert_eq!(
        q("1 LBR").compare(&q("453.59 GRM"), &c),
        Ok(Ordering::Greater)
    );
    assert_eq!(
        q("1 KGM").compare(&q("1 LTR"), &c),
        Err(CatalogProblem::WrongDimension)
    );
}

#[test]
fn a_sum_is_in_the_unit_of_the_first_and_exact() {
    let c = catalog();
    assert_eq!(
        q("1 KGM").sum(&q("500 GRM"), &c, 3).unwrap().to_string(),
        "1.5 KGM"
    );
    assert_eq!(
        q("0.1 KGM").sum(&q("0.2 KGM"), &c, 3).unwrap().to_string(),
        "0.3 KGM"
    );
    assert_eq!(
        q("2 H87").sum(&q("3 H87"), &c, 3).unwrap().to_string(),
        "5 H87"
    );
}

#[test]
fn units_that_count_different_things_are_never_mixed() {
    let c = catalog();
    assert_eq!(
        q("2 H87").sum(&q("3 C62"), &c, 3),
        Err(CatalogProblem::WrongDimension)
    );
    assert_eq!(
        q("1 KGM").convert(&c, &unit("LTR"), 3),
        Err(CatalogProblem::WrongDimension)
    );
    assert_eq!(
        q("1 KGM").convert(&c, &unit("ZZZ"), 3),
        Err(CatalogProblem::UnknownUnit)
    );
    assert_eq!(
        q("1 ZZZ").convert(&c, &unit("KGM"), 3),
        Err(CatalogProblem::UnknownUnit)
    );
}
