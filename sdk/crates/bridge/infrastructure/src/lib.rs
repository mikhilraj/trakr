//! Bridge infrastructure: the SQLite FTS5 spill store, agent host config files and the
//! environment diagnostics behind `doctor`.

/*
Purpose: The `adapters` module declares `environment_diagnostics_adapter`, `fs_host_config_adapter`.
It belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the infrastructure layer, which implements domain
ports against SQLite, the filesystem, tree-sitter and git. Its submodules are
`environment_diagnostics_adapter`, `fs_host_config_adapter`. This keeps the behaviour of `adapters`
explicit for every caller in the bridge module.

Actors:
- `environment_diagnostics_adapter` - the environment diagnostics adapter submodule
- `fs_host_config_adapter` - the fs host config adapter submodule

Message Types:
- `environment_diagnostics_adapter` - the environment diagnostics adapter submodule
- `fs_host_config_adapter` - the fs host config adapter submodule

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod adapters;

/*
Purpose: The `repositories` module declares `sqlite_spill_repository`. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the infrastructure layer, which implements domain ports against SQLite, the
filesystem, tree-sitter and git. Its submodules are `sqlite_spill_repository`. This keeps the
behaviour of `repositories` explicit for every caller in the bridge module.

Actors:
- `sqlite_spill_repository` - the sqlite spill repository submodule

Message Types:
- `sqlite_spill_repository` - the sqlite spill repository submodule

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod repositories;

pub use adapters::environment_diagnostics_adapter::EnvironmentDiagnosticsAdapter;
pub use adapters::fs_host_config_adapter::FsHostConfigAdapter;
pub use repositories::sqlite_spill_repository::SqliteSpillRepository;
