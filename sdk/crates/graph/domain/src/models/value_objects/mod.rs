/*
Module Purpose: The `diff_spec` module holds `DiffSpec`, `parse`, `label`. It belongs to the graph
module, which turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports.

Value Object Pattern: `diff_spec` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `diff_spec` explicit for every caller in the graph module.

Contains:
- `DiffSpec` - the diff spec item
- `parse` - the parse item
- `label` - the label item

Immutability Contract: `diff_spec` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `diff_spec` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `diff_spec` performs no runtime validation of its own; the types of its inputs
already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `diff_spec` from the graph services with already validated inputs and use the
result directly.

Domain Context: `diff_spec` gathers the diff spec items of the graph domain crate under one path.
`diff_spec` keeps each diff spec item in its own file so every item has one home.

Related Modules:
- `DiffSpec` - the diff spec item
- `parse` - the parse item
- `label` - the label item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod diff_spec;

/*
Module Purpose: The `file_change` module holds `FileChange`, `parse_unified`, `touches`. It belongs
to the graph module, which turns indexed definitions and references into a weighted symbol graph
that powers the ranked repo map and change impact reports.

Value Object Pattern: `file_change` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `file_change` explicit for every caller in the graph module.

Contains:
- `FileChange` - the file change item
- `parse_unified` - the parse unified item
- `touches` - the touches item

Immutability Contract: `file_change` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `file_change` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `file_change` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `file_change` from the graph services with already validated inputs and use the
result directly.

Domain Context: `file_change` gathers the file change items of the graph domain crate under one
path. `file_change` keeps each file change item in its own file so every item has one home.

Related Modules:
- `FileChange` - the file change item
- `parse_unified` - the parse unified item
- `touches` - the touches item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod file_change;
