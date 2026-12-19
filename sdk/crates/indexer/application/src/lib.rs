//! Indexer application layer: incremental indexing and symbol search.

/*
Module Title: Indexer Application Dtos

Module Description: The `dtos` module declares `index_report_dto`. It belongs to the indexer module,
which walks the workspace, parses supported source files with tree-sitter and records their symbols
and references in the local index.

Application Responsibility:
- `dtos` gathers the dtos items of the indexer application crate under one path
- `dtos` keeps each dtos item in its own file so every item has one home

Key Constants:
- `index_report_dto` - the index report dto submodule

Cross-Cutting Usage:
- import items through the `dtos` path from the infrastructure and presentation crates rather than
  reaching into private files
- add a new dtos item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `dtos` gathers the dtos items of the indexer application crate under one path
- `dtos` keeps each dtos item in its own file so every item has one home

Usage Guidelines: Import items through the `dtos` path from the infrastructure and presentation
crates rather than reaching into private files. Add a new dtos item as its own file under this
module and declare it in its `mod.rs`.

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
pub mod dtos;

/*
Module Title: Indexer Application Orchestration

Module Description: The `orchestration` module declares `services`. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index.

Application Responsibility:
- `orchestration` gathers the orchestration items of the indexer application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Key Constants:
- `services` - the services submodule

Cross-Cutting Usage:
- import items through the `orchestration` path from the infrastructure and presentation crates
  rather than reaching into private files
- add a new orchestration item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `orchestration` gathers the orchestration items of the indexer application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Usage Guidelines: Import items through the `orchestration` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new orchestration item as its own
file under this module and declare it in its `mod.rs`.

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
pub mod orchestration;

pub use dtos::index_report_dto::{FailedFile, IndexReport};
pub use orchestration::services::index_application_service::IndexApplicationService;
