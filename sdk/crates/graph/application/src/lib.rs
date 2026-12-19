//! Graph application layer: the ranked repo map and the change impact analysis.

/*
Module Title: Graph Application Dtos

Module Description: The `dtos` module declares `impact_report_dto`, `repo_map_dto`. It belongs to
the graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Application Responsibility:
- `dtos` gathers the dtos items of the graph application crate under one path
- `dtos` keeps each dtos item in its own file so every item has one home

Key Constants:
- `impact_report_dto` - the impact report dto submodule
- `repo_map_dto` - the repo map dto submodule

Cross-Cutting Usage:
- import items through the `dtos` path from the infrastructure and presentation crates rather than
  reaching into private files
- add a new dtos item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `dtos` gathers the dtos items of the graph application crate under one path
- `dtos` keeps each dtos item in its own file so every item has one home

Usage Guidelines: Import items through the `dtos` path from the infrastructure and presentation
crates rather than reaching into private files. Add a new dtos item as its own file under this
module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Graph context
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
Module Title: Graph Application Orchestration

Module Description: The `orchestration` module declares `services`. It belongs to the graph module,
which turns indexed definitions and references into a weighted symbol graph that powers the ranked
repo map and change impact reports.

Application Responsibility:
- `orchestration` gathers the orchestration items of the graph application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Key Constants:
- `services` - the services submodule

Cross-Cutting Usage:
- import items through the `orchestration` path from the infrastructure and presentation crates
  rather than reaching into private files
- add a new orchestration item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `orchestration` gathers the orchestration items of the graph application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Usage Guidelines: Import items through the `orchestration` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new orchestration item as its own
file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Graph context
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

pub use dtos::impact_report_dto::{AffectedTest, ImpactReport, ImpactSymbol};
pub use dtos::repo_map_dto::{MapEntry, RepoMap};
pub use orchestration::services::impact_application_service::ImpactApplicationService;
pub use orchestration::services::repo_map_application_service::RepoMapApplicationService;
