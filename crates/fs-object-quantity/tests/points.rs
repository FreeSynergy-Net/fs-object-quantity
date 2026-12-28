//! Rows of the exact temperature points and the US kitchen units.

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
fn a_temperature_is_a_point_with_an_offset_and_two_points_are_not_added() {
    let c = catalog();
    assert_eq!(
        q("0 CEL").convert(&c, &unit("KEL"), 3).unwrap().to_string(),
        "273.15 KEL"
    );
    assert_eq!(
        q("273.15 KEL")
            .convert(&c, &unit("CEL"), 3)
            .unwrap()
            .to_string(),
        "0 CEL"
    );
    assert_eq!(
        q("0 CEL").compare(&q("273.15 KEL"), &c),
        Ok(Ordering::Equal)
    );
    assert_eq!(
        q("20 CEL").sum(&q("5 KEL"), &c, 3),
        Err(CatalogProblem::WrongDimension)
    );
}

#[test]
fn fahrenheit_is_an_exact_point_with_a_fraction_for_factor_and_offset() {
    let c = catalog();
    assert_eq!(
        q("32 FAH")
            .convert(&c, &unit("CEL"), 3)
            .unwrap()
            .to_string(),
        "0 CEL"
    );
    assert_eq!(
        q("212 FAH")
            .convert(&c, &unit("CEL"), 3)
            .unwrap()
            .to_string(),
        "100 CEL"
    );
    assert_eq!(
        q("98.6 FAH")
            .convert(&c, &unit("CEL"), 3)
            .unwrap()
            .to_string(),
        "37 CEL"
    );
    assert_eq!(
        q("37 CEL")
            .convert(&c, &unit("FAH"), 3)
            .unwrap()
            .to_string(),
        "98.6 FAH"
    );
    assert_eq!(q("98.6 FAH").compare(&q("37 CEL"), &c), Ok(Ordering::Equal));
    assert_eq!(
        q("-40 FAH")
            .convert(&c, &unit("CEL"), 3)
            .unwrap()
            .to_string(),
        "-40 CEL"
    );
}

#[test]
fn the_us_kitchen_units_have_one_fixed_size_each() {
    let c = catalog();
    assert_eq!(
        q("1 G24").convert(&c, &unit("MLT"), 3).unwrap().to_string(),
        "14.78676478125 MLT"
    );
    assert_eq!(q("3 G25").compare(&q("1 G24"), &c), Ok(Ordering::Equal));
    assert_eq!(q("16 G24").compare(&q("1 G21"), &c), Ok(Ordering::Equal));
    assert_eq!(
        q("1 G21").convert(&c, &unit("MLT"), 3).unwrap().to_string(),
        "236.5882365 MLT"
    );
}
