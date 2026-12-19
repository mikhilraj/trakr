/*
Module Title: Folder Application Fold Result Dto

Module Description: The `fold_result_dto` module holds `fold_outcome_json`, `ExpandedRegion`,
`ExpandResult`, `to_json`. It belongs to the folder module, which folds source files into
token-budgeted outlines that an agent can expand back to the exact original text.

DTOs Provided:
- `fold_outcome_json` - the fold outcome json item
- `ExpandedRegion` - the expanded region item
- `ExpandResult` - the expand result item
- `to_json` - the to json item

Domain Model Mapping: `fold_result_dto` has the domain model mapping expected of the folder
application layer and adds no special behaviour of its own. This keeps the behaviour of
`fold_result_dto` explicit for every caller in the folder module.

Serialization: `fold_result_dto` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`fold_result_dto` explicit for every caller in the folder module.

Validation:
- `fold_result_dto` performs no runtime validation; typed inputs carry every invariant
- `fold_result_dto` applies the same rule on every call, independent of call order

API Stability: `fold_result_dto` is public API of the folder application crate; changing its
signature is a breaking change for its callers within the workspace. This keeps the behaviour of
`fold_result_dto` explicit for every caller in the folder module.

Usage Context: Import items through the `fold_result_dto` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new fold result dto item as its
own file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Folder context
Team: Engine maintainers

Related Modules:
- `fold_outcome_json` - the fold outcome json item
- `ExpandedRegion` - the expanded region item
- `ExpandResult` - the expand result item
- `to_json` - the to json item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod fold_result_dto;
