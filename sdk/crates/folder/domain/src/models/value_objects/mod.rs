/*
Module Purpose: The `fold_region` module holds `FoldRegion`. It belongs to the folder module, which
folds source files into token-budgeted outlines that an agent can expand back to the exact original
text. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Value Object Pattern: `fold_region` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `fold_region` explicit for every caller in the folder module.

Contains:
- `FoldRegion` - the fold region item
- `fold_region` applies the same rule on every call, independent of call order

Immutability Contract: `fold_region` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `fold_region` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `fold_region` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `fold_region` from the folder services with already validated inputs and use
the result directly.

Domain Context: `fold_region` gathers the fold region items of the folder domain crate under one
path. `fold_region` keeps each fold region item in its own file so every item has one home.

Related Modules:
- `FoldRegion` - the fold region item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod fold_region;
