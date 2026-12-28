# fs-object-quantity

The quantity: an exact amount and the unit it is counted in, written `250 GRM`. It asks the unit's catalog to convert, compare and add; a stored value stays as entered. The crate brings `Quantity`, `QuantityKind`, `QuantityProblem`. An object is made only through the contract: `Object::<QuantityKind>::make(id, "250 GRM")`.

The kind declares: marking `Open`, sight owner, AI ceiling `Read`. A change of any of them is a change of the kind (the golden row in `tests/declaration.rs`).

Not here: the number (`fs-object-amount`), the units and their factors (`fs-object-unit`), money.

AI participation: written with Claude Sonnet 5.5.
