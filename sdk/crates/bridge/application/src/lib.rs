//! Bridge application layer: the engine facade behind every CLI command and MCP tool, with
//! argument validation, FTS5 output spillover, host connection and diagnostics.

/*
Module Title: Bridge Application Orchestration

Module Description: The `orchestration` module declares `services`. It belongs to the bridge module,
which exposes the engine to coding agents through the command-line interface and the stdio MCP
server.

Application Responsibility:
- `orchestration` gathers the orchestration items of the bridge application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Key Constants:
- `services` - the services submodule

Cross-Cutting Usage:
- import items through the `orchestration` path from the infrastructure and presentation crates
  rather than reaching into private files
- add a new orchestration item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `orchestration` gathers the orchestration items of the bridge application crate under one path
- `orchestration` keeps each orchestration item in its own file so every item has one home

Usage Guidelines: Import items through the `orchestration` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new orchestration item as its own
file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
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
pub mod orchestration;

/*
Module Title: Bridge Application Transformation

Module Description: The `transformation` module declares `validators`. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server.

Application Responsibility:
- `transformation` gathers the transformation items of the bridge application crate under one path
- `transformation` keeps each transformation item in its own file so every item has one home

Key Constants:
- `validators` - the validators submodule

Cross-Cutting Usage:
- import items through the `transformation` path from the infrastructure and presentation crates
  rather than reaching into private files
- add a new transformation item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `transformation` gathers the transformation items of the bridge application crate under one path
- `transformation` keeps each transformation item in its own file so every item has one home

Usage Guidelines: Import items through the `transformation` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new transformation item as its
own file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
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
pub mod transformation;

pub use orchestration::services::engine_application_service::{Engine, EngineParts};
pub use orchestration::services::host_setup_application_service::HostSetupApplicationService;
pub use orchestration::services::spill_application_service::SpillApplicationService;
pub use shared_api_domain::identity;
pub use shared_api_domain::limits;
pub use shared_api_domain::mcp_tools;
pub use shared_api_domain::{EngineError, ErrorCode, Json, JsonError};
pub use transformation::validators::tool_args_validator::ToolArgs;
