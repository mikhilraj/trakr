/*
Module Purpose: The `diagnostics_service` module holds `Diagnostics`. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the domain layer, which holds pure types and rules and performs no I/O. It
exports `Diagnostics`. This keeps the behaviour of `diagnostics_service` explicit for every caller
in the bridge module.

Contract Philosophy: `diagnostics_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`diagnostics_service` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Key Contracts:
- `Diagnostics` - the diagnostics item
- `diagnostics_service` applies the same rule on every call, independent of call order

Implementation Location: `diagnostics_service` lives in
`sdk/crates/bridge/domain/src/interfaces/services/mod.rs`, inside the bridge domain crate. This
keeps the behaviour of `diagnostics_service` explicit for every caller in the bridge module.

Usage Patterns: Call `diagnostics_service` from the bridge services with already validated inputs
and use the result directly. This keeps the behaviour of `diagnostics_service` explicit for every
caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Design Principles: `diagnostics_service` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`diagnostics_service` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Related Modules: `Diagnostics` - the diagnostics item. This keeps the behaviour of
`diagnostics_service` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod diagnostics_service;

/*
Module Purpose: The `host_config_service` module holds `HostConfigFiles`. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the domain layer, which holds pure types and rules and performs no I/O. It
exports `HostConfigFiles`. This keeps the behaviour of `host_config_service` explicit for every
caller in the bridge module.

Contract Philosophy: `host_config_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`host_config_service` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Key Contracts:
- `HostConfigFiles` - the host config files item
- `host_config_service` applies the same rule on every call, independent of call order

Implementation Location: `host_config_service` lives in
`sdk/crates/bridge/domain/src/interfaces/services/mod.rs`, inside the bridge domain crate. This
keeps the behaviour of `host_config_service` explicit for every caller in the bridge module.

Usage Patterns: Call `host_config_service` from the bridge services with already validated inputs
and use the result directly. This keeps the behaviour of `host_config_service` explicit for every
caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Design Principles: `host_config_service` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`host_config_service` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Related Modules: `HostConfigFiles` - the host config files item. This keeps the behaviour of
`host_config_service` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod host_config_service;
