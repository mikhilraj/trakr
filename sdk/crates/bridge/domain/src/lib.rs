//! Bridge domain: spill records and pagination, agent host kinds and their config merging,
//! and the diagnostics vocabulary. Pure standard library.

/*
Module Title: Bridge Domain Interfaces

Module Description: The `interfaces` module declares `repositories`, `services`. It belongs to the
bridge module, which exposes the engine to coding agents through the command-line interface and the
stdio MCP server.

Domain Responsibility:
- `interfaces` gathers the interfaces items of the bridge domain crate under one path
- `interfaces` keeps each interfaces item in its own file so every item has one home

Key Constants:
- `repositories` - the repositories submodule
- `services` - the services submodule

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
Bounded Context: Bridge context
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
Module Title: Bridge Domain Models

Module Description: The `models` module declares `aggregates`, `entities`, `value_objects`. It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server.

Domain Responsibility:
- `models` gathers the models items of the bridge domain crate under one path
- `models` keeps each models item in its own file so every item has one home

Key Constants:
- `aggregates` - the aggregates submodule
- `entities` - the entities submodule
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
Bounded Context: Bridge context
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

pub use interfaces::repositories::spill_repository::{SpillPage, SpillRepository};
pub use interfaces::services::diagnostics_service::Diagnostics;
pub use interfaces::services::host_config_service::HostConfigFiles;
pub use models::aggregates::host_config::{merge_codex_toml, merge_json_config};
pub use models::entities::spill_record::{SpillRecord, paginate, summarize};
pub use models::value_objects::diagnostic_check::DiagnosticCheck;
pub use models::value_objects::host_kind::HostKind;
pub use models::value_objects::server_launch::ServerLaunch;
pub use models::value_objects::spill_hit::SpillHit;
