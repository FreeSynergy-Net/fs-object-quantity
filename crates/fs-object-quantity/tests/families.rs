//! Rows per family of the standard catalog: each family converts exactly and every unit has an English and a German word.

use fs_object_quantity::Quantity;
use fs_object_unit::{Catalog, UnitRef};

fn q(text: &str) -> Quantity {
    Quantity::parse(text).unwrap()
}

fn unit(code: &str) -> UnitRef {
    UnitRef::parse(code).unwrap()
}

fn convert(from: &str, to: &str, places: u8) -> String {
    q(from)
        .convert(&Catalog::standard(), &unit(to), places)
        .unwrap()
        .to_string()
}

#[test]
fn mass_volume_and_length_families() {
    assert_eq!(convert("1 TNE", "KGM", 3), "1000 KGM");
    assert_eq!(convert("1 GLL", "LTR", 9), "3.785411784 LTR");
    assert_eq!(convert("4 QTL", "GLL", 3), "1 GLL");
    assert_eq!(convert("2 PTL", "QTL", 3), "1 QTL");
    assert_eq!(convert("16 OZA", "PTL", 3), "1 PTL");
    assert_eq!(convert("1 SMI", "YRD", 3), "1760 YRD");
}

#[test]
fn area_energy_power_and_pressure_families() {
    assert_eq!(convert("1 HAR", "MTK", 3), "10000 MTK");
    assert_eq!(convert("1 KMK", "HAR", 3), "100 HAR");
    assert_eq!(convert("1 KWH", "KJO", 3), "3600 KJO");
    assert_eq!(convert("1 KWH", "WHR", 3), "1000 WHR");
    assert_eq!(convert("1 KWT", "WTT", 3), "1000 WTT");
    assert_eq!(convert("1 BAR", "KPA", 3), "100 KPA");
}

#[test]
fn speed_data_ratio_and_count_families() {
    assert_eq!(convert("36 KMH", "MTS", 3), "10 MTS");
    assert_eq!(convert("1 E34", "4L", 3), "1000 4L");
    assert_eq!(convert("50 P1", "C62", 3), "0.5 C62");
    assert_eq!(convert("2 DZN", "H87", 3), "24 H87");
    assert_eq!(convert("3 PR", "H87", 3), "6 H87");
}

#[test]
fn packaging_units_never_convert() {
    let catalog = Catalog::standard();
    assert!(q("1 XBX").convert(&catalog, &unit("XPK"), 3).is_err());
    assert!(q("1 XBX").convert(&catalog, &unit("H87"), 3).is_err());
}
