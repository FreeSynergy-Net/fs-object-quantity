//! Pattern: Value kind of the object contract - the quantity as a kind of object (`QuantityKind`), with its value type [`Quantity`]
//! (an exact [`fs_object_amount::Amount`] and the [`fs_object_unit::UnitRef`] it is counted in, written `250 GRM`) and its refusal
//! [`QuantityProblem`].
//!
//! A quantity converts, compares and adds by asking the unit's catalog ([`Quantity::convert`], [`Quantity::compare`], [`Quantity::sum`]); a
//! stored value stays as entered. Not here: the number (`fs-object-amount`), the units and their factors (`fs-object-unit`), money.
//! The optional feature `serde` adds the text form.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod convert;
mod kind;
mod problem;
mod quantity;
#[cfg(feature = "serde")]
mod serde_text;

pub use kind::QuantityKind;
pub use problem::QuantityProblem;
pub use quantity::Quantity;
