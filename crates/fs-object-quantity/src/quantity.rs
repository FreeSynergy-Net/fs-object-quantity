//! `Quantity`: an amount and the unit it is counted in (`250 GRM`). Parse, write and equal; converting asks the unit's catalog.
//!
//! Pattern: Value Object - the pair of [`Amount`] and [`UnitRef`]; conversion, comparison and sum are in `convert.rs` and ask the
//! catalog of `fs-object-unit`. Money is not a quantity. A stored value stays as entered: a conversion makes a new quantity.

use std::fmt;
use std::str::FromStr;

use fs_object_amount::Amount;
use fs_object_unit::UnitRef;

use crate::QuantityProblem;

/// An amount in a unit: `500 GRM`, `2 C62`. Two quantities are equal when the amounts are equal numbers and the units are the same
/// code (`500 GRM` is not `0.5 KGM` here: that is a conversion).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Quantity {
    amount: Amount,
    unit: UnitRef,
}

impl Quantity {
    /// The quantity of an amount in a unit.
    #[must_use]
    pub const fn new(amount: Amount, unit: UnitRef) -> Self {
        Self { amount, unit }
    }

    /// The quantity written as `<amount> <unit>`: one space between, nothing before or after.
    ///
    /// # Errors
    /// `Empty` for no text, `Character` when the text is not two parts split by exactly one space, otherwise the refusal of
    /// [`Amount::parse`] or of [`UnitRef::parse`].
    pub fn parse(text: &str) -> Result<Self, QuantityProblem> {
        if text.is_empty() {
            return Err(QuantityProblem::Empty);
        }
        let (amount, unit) = text.split_once(' ').ok_or(QuantityProblem::Character)?;
        Ok(Self {
            amount: Amount::parse(amount).map_err(QuantityProblem::Amount)?,
            unit: UnitRef::parse(unit).map_err(QuantityProblem::Unit)?,
        })
    }

    /// The amount.
    #[must_use]
    pub const fn amount(&self) -> Amount {
        self.amount
    }

    /// The unit.
    #[must_use]
    pub const fn unit(&self) -> &UnitRef {
        &self.unit
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.unit)
    }
}

impl FromStr for Quantity {
    type Err = QuantityProblem;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}
