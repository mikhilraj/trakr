//! Deps domain: locked packages, the nine lockfile formats of the five ecosystems, API items
//! and their ranking and byte-budgeted rendering. Pure standard library.

/*
Module Title: Deps Domain Interfaces

Module Description: The `interfaces` module declares `services`. It belongs to the deps module,
which resolves lockfile-exact dependency versions and serves their documentation from local package
caches without network access.

Domain Responsibility:
- `interfaces` gathers the interfaces items of the deps domain crate under one path
- `interfaces` keeps each interfaces item in its own file so every item has one home

Key Constants:
- `services` - the services submodule
- `interfaces` applies the same rule on every call, independent of call order

Cross-Cutting Usage:
- import items through the `interfaces` path from the application crates rather than reaching into
  private files
- add a new interfaces item as its own file under this module and declare it in its `mod.rs`

Business Rules:
- items under `interfaces` depend only on the layers below the domain layer
- each file under `interfaces` holds one primary item named after the file

Usage Guidelines: Import items through the `interfaces` path from the application crates rather than
reaching into private files. Add a new interfaces item as its own file under this module and declare
it in its `mod.rs`.

Architecture Layer: Domain layer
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
pub mod interfaces;

/*
Module Title: Deps Domain Models

Module Description: The `models` module declares `aggregates`, `value_objects`. It belongs to the
deps module, which resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access.

Domain Responsibility:
- `models` gathers the models items of the deps domain crate under one path
- `models` keeps each models item in its own file so every item has one home

Key Constants:
- `aggregates` - the aggregates submodule
- `value_objects` - the value objects submodule

Cross-Cutting Usage:
- import items through the `models` path from the application crates rather than reaching into
  private files
- add a new models item as its own file under this module and declare it in its `mod.rs`

Business Rules:
- items under `models` depend only on the layers below the domain layer
- each file under `models` holds one primary item named after the file

Usage Guidelines: Import items through the `models` path from the application crates rather than
reaching into private files. Add a new models item as its own file under this module and declare it
in its `mod.rs`.

Architecture Layer: Domain layer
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
pub mod models;

pub use interfaces::services::api_extractor_service::ApiExtractor;
pub use interfaces::services::dependency_source_service::DependencySources;
pub use interfaces::services::project_files_service::ProjectFiles;
pub use models::aggregates::api_docs::{ApiDocs, render_api_docs};
pub use models::aggregates::lockfile::{LockfileKind, parse_lockfile};
pub use models::value_objects::api_item::ApiItem;
pub use models::value_objects::locked_package::{LockedPackage, normalize_pypi};
pub use models::value_objects::package_source::PackageSource;
