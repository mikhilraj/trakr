/*
Module Title: Indexer Application Index Report Dto

Module Description: The `index_report_dto` module holds `FailedFile`, `IndexReport`, `to_json`. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index.

DTOs Provided:
- `FailedFile` - the failed file item
- `IndexReport` - the index report item
- `to_json` - the to json item

Domain Model Mapping: `index_report_dto` has the domain model mapping expected of the indexer
application layer and adds no special behaviour of its own. This keeps the behaviour of
`index_report_dto` explicit for every caller in the indexer module.

Serialization: `index_report_dto` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`index_report_dto` explicit for every caller in the indexer module.

Validation:
- `index_report_dto` performs no runtime validation; typed inputs carry every invariant
- `index_report_dto` applies the same rule on every call, independent of call order

API Stability: `index_report_dto` is public API of the indexer application crate; changing its
signature is a breaking change for its callers within the workspace. This keeps the behaviour of
`index_report_dto` explicit for every caller in the indexer module.

Usage Context: Import items through the `index_report_dto` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new index report dto item as its
own file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Indexer context
Team: Engine maintainers

Related Modules:
- `FailedFile` - the failed file item
- `IndexReport` - the index report item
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
pub mod index_report_dto;
