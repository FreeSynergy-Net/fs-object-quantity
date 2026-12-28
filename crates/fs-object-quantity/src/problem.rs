//! Why a text is no quantity.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each; the two parts keep their own refusal.

use std::fmt;

use fs_object_amount::AmountProblem;
use fs_object_unit::UnitProblem;

/// Why a text is no quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum QuantityProblem {
    /// Nothing typed.
    Empty,
    /// Not two parts split by exactly one space.
    Character,
    /// The amount part is refused.
    Amount(AmountProblem),
    /// The unit part is refused.
    Unit(UnitProblem),
}

impl QuantityProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Empty => "quantity-empty",
            Self::Character => "quantity-character",
            Self::Amount(problem) => problem.word(),
            Self::Unit(problem) => problem.word(),
        }
    }
}

impl fmt::Display for QuantityProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for QuantityProblem {}
