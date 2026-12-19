/*
Module Title: Indexer Application Services

Module Description: The `services` module declares `index_application_service`. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Handlers Provided:
- `index_application_service` - the index application service submodule

Handler Naming:
- `services` gathers the services items of the indexer application crate under one path
- `services` keeps each services item in its own file so every item has one home

Service Dependencies:
- `index_application_service` - the index application service submodule
- `services` applies the same rule on every call, independent of call order
- the indexer module relies on `services` behaving exactly as described here

Online-Only Handlers:
- `services` gathers the services items of the indexer application crate under one path
- `services` keeps each services item in its own file so every item has one home

Architecture Layer: Application layer
Bounded Context: Indexer context
Team: Engine maintainers

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod services;
