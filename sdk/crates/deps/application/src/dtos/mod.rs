/*
Module Title: Deps Application Deps Docs Dto

Module Description: The `deps_docs_dto` module holds `DepsList`, `to_json`, `DepsDocs`, `to_json`.
It belongs to the deps module, which resolves lockfile-exact dependency versions and serves their
documentation from local package caches without network access. It sits in the application layer,
which orchestrates domain rules and ports into use cases without touching storage directly.

DTOs Provided:
- `DepsList` - the deps list item
- `to_json` - the to json item
- `DepsDocs` - the deps docs item
- `to_json` - the to json item

Domain Model Mapping: `deps_docs_dto` has the domain model mapping expected of the deps application
layer and adds no special behaviour of its own. This keeps the behaviour of `deps_docs_dto` explicit
for every caller in the deps module.

Serialization: `deps_docs_dto` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`deps_docs_dto` explicit for every caller in the deps module.

Validation:
- `deps_docs_dto` performs no runtime validation; typed inputs carry every invariant
- `deps_docs_dto` applies the same rule on every call, independent of call order

API Stability: `deps_docs_dto` is public API of the deps application crate; changing its signature
is a breaking change for its callers within the workspace. This keeps the behaviour of
`deps_docs_dto` explicit for every caller in the deps module.

Usage Context: Import items through the `deps_docs_dto` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new deps docs dto item as its own
file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Deps context
Team: Engine maintainers

Related Modules:
- `DepsList` - the deps list item
- `to_json` - the to json item
- `DepsDocs` - the deps docs item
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
pub mod deps_docs_dto;
