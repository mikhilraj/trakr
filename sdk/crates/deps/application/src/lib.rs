//! Deps application layer: list locked packages and render one package's public API docs.

/*
Module Title: Deps Application Dtos

Module Description: The `dtos` module declares `deps_docs_dto`. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access.

Application Responsibility:
- `dtos` gathers the dtos items of the deps application crate under one path
- `dtos` keeps each dtos item in its own file so every item has one home

Key Constants:
- `deps_docs_dto` - the deps docs dto submodule

Cross-Cutting Usage:
- import items through the `dtos` path from the infrastructure and presentation crates rather than
  reaching into private files
- add a new dtos item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `dtos` gathers the dtos items of the deps application crate under one path
- `dtos` keeps each dtos item in its own file so every item has one home

Usage Guidelines: Import items through the `dtos` path from the infrastructure and presentation
crates rather than reaching into private files. Add a new dtos item as its own file under this
module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Deps context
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
Module Title: Deps Application Orchestration

Module Description: The `orchestration` module declares `services`. It belongs to the deps module,
which resolves lockfile-exact dependency versions and serves their documentation from local package
caches without network access.

Application Responsibility:
- `orchestration` gathers the orchestration items of the deps application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Key Constants:
- `services` - the services submodule

Cross-Cutting Usage:
- import items through the `orchestration` path from the infrastructure and presentation crates
  rather than reaching into private files
- add a new orchestration item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `orchestration` gathers the orchestration items of the deps application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Usage Guidelines: Import items through the `orchestration` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new orchestration item as its own
file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Deps context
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

pub use dtos::deps_docs_dto::{DepsDocs, DepsList};
pub use orchestration::services::deps_docs_application_service::DepsDocsApplicationService;
