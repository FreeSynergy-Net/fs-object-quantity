//! A quantity converted, compared and added by asking the unit's catalog.
//!
//! Pattern: Tell, don't ask - the quantity hands its amount and unit to the catalog (`fs-object-unit`), which knows the factors; the
//! quantity itself never changes: a conversion makes a new one.

use std::cmp::Ordering;

use fs_object_unit::{Catalog, CatalogProblem, UnitRef};

use crate::Quantity;

impl Quantity {
    /// This quantity in another unit of its dimension: the exact result with the fewest digits, or rounded half to even at `places`
    /// when it does not end.
    ///
    /// # Errors
    /// The catalog's `UnknownUnit`, `WrongDimension` or `Overflow`.
    pub fn convert(
        &self,
        catalog: &Catalog,
        to: &UnitRef,
        places: u8,
    ) -> Result<Self, CatalogProblem> {
        let amount = catalog.convert(self.amount(), self.unit(), to, places)?;
        Ok(Self::new(amount, to.clone()))
    }

    /// The order of two quantities of one dimension, compared exactly.
    ///
    /// # Errors
    /// The catalog's `UnknownUnit`, `WrongDimension` or `Overflow`.
    pub fn compare(&self, other: &Self, catalog: &Catalog) -> Result<Ordering, CatalogProblem> {
        catalog.compare((self.amount(), self.unit()), (other.amount(), other.unit()))
    }

    /// The sum of two quantities of one dimension, written in the unit of the first. Two temperature points are not added.
    ///
    /// # Errors
    /// The catalog's `UnknownUnit`, `WrongDimension` or `Overflow`.
    pub fn sum(&self, other: &Self, catalog: &Catalog, places: u8) -> Result<Self, CatalogProblem> {
        let amount = catalog.sum(
            (self.amount(), self.unit()),
            (other.amount(), other.unit()),
            places,
        )?;
        Ok(Self::new(amount, self.unit().clone()))
    }
}
