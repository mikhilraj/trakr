//! Folder application layer: fold a file to a byte budget and expand folds back.

/*
Module Title: Folder Application Dtos

Module Description: The `dtos` module declares `fold_result_dto`. It belongs to the folder module,
which folds source files into token-budgeted outlines that an agent can expand back to the exact
original text.

Application Responsibility:
- `dtos` gathers the dtos items of the folder application crate under one path
- `dtos` keeps each dtos item in its own file so every item has one home

Key Constants:
- `fold_result_dto` - the fold result dto submodule

Cross-Cutting Usage:
- import items through the `dtos` path from the infrastructure and presentation crates rather than
  reaching into private files
- add a new dtos item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `dtos` gathers the dtos items of the folder application crate under one path
- `dtos` keeps each dtos item in its own file so every item has one home

Usage Guidelines: Import items through the `dtos` path from the infrastructure and presentation
crates rather than reaching into private files. Add a new dtos item as its own file under this
module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Folder context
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
Module Title: Folder Application Orchestration

Module Description: The `orchestration` module declares `services`. It belongs to the folder module,
which folds source files into token-budgeted outlines that an agent can expand back to the exact
original text.

Application Responsibility:
- `orchestration` gathers the orchestration items of the folder application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Key Constants:
- `services` - the services submodule

Cross-Cutting Usage:
- import items through the `orchestration` path from the infrastructure and presentation crates
  rather than reaching into private files
- add a new orchestration item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `orchestration` gathers the orchestration items of the folder application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Usage Guidelines: Import items through the `orchestration` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new orchestration item as its own
file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Folder context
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

pub use dtos::fold_result_dto::{ExpandResult, ExpandedRegion, fold_outcome_json};
pub use orchestration::services::fold_application_service::FoldApplicationService;
