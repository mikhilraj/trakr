/*
Purpose: The `environment_diagnostics_adapter` module holds `EnvironmentDiagnosticsAdapter`, `new`.
It belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the infrastructure layer, which implements domain
ports against SQLite, the filesystem, tree-sitter and git. It exports
`EnvironmentDiagnosticsAdapter`, `new`. This keeps the behaviour of
`environment_diagnostics_adapter` explicit for every caller in the bridge module.

External Service: `environment_diagnostics_adapter` has the external service expected of the bridge
infrastructure layer and adds no special behaviour of its own.

Implements:
- `EnvironmentDiagnosticsAdapter` - the environment diagnostics adapter item
- `new` - the new item

Integration Approach: `environment_diagnostics_adapter` has the integration approach expected of the
bridge infrastructure layer and adds no special behaviour of its own.

Contents:
- `EnvironmentDiagnosticsAdapter` - the environment diagnostics adapter item
- `new` - the new item

Performance Considerations: `environment_diagnostics_adapter` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `environment_diagnostics_adapter` itself has no failure mode; the operations that
use it return `Result` values with the engine error codes.

Serialization Strategy: `environment_diagnostics_adapter` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `environment_diagnostics_adapter` works on local workspace data only,
sends nothing over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `EnvironmentDiagnosticsAdapter` - the environment diagnostics adapter item
- `new` - the new item

Related Modules:
- `EnvironmentDiagnosticsAdapter` - the environment diagnostics adapter item
- `new` - the new item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod environment_diagnostics_adapter;

/*
Purpose: The `fs_host_config_adapter` module holds `FsHostConfigAdapter`, `new`. It belongs to the
bridge module, which exposes the engine to coding agents through the command-line interface and the
stdio MCP server. It sits in the infrastructure layer, which implements domain ports against SQLite,
the filesystem, tree-sitter and git. It exports `FsHostConfigAdapter`, `new`. This keeps the
behaviour of `fs_host_config_adapter` explicit for every caller in the bridge module.

External Service: `fs_host_config_adapter` has the external service expected of the bridge
infrastructure layer and adds no special behaviour of its own.

Implements:
- `FsHostConfigAdapter` - the fs host config adapter item
- `new` - the new item

Integration Approach: `fs_host_config_adapter` has the integration approach expected of the bridge
infrastructure layer and adds no special behaviour of its own.

Contents:
- `FsHostConfigAdapter` - the fs host config adapter item
- `new` - the new item

Performance Considerations: `fs_host_config_adapter` runs in constant time apart from the allocation
of the value it returns.

Error Handling: `fs_host_config_adapter` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Serialization Strategy: `fs_host_config_adapter` maps between the in-memory domain values and their
stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `fs_host_config_adapter` works on local workspace data only, sends
nothing over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `FsHostConfigAdapter` - the fs host config adapter item
- `new` - the new item

Related Modules:
- `FsHostConfigAdapter` - the fs host config adapter item
- `new` - the new item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod fs_host_config_adapter;
