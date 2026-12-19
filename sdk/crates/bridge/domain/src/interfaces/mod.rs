/*
Module Purpose: The `repositories` module declares `spill_repository`. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the domain layer, which holds pure types and rules and performs no I/O. Its
submodules are `spill_repository`. This keeps the behaviour of `repositories` explicit for every
caller in the bridge module.

Contract Philosophy: `repositories` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`repositories` explicit for every caller in the bridge module. The bridge module exposes the engine
to coding agents through the command-line interface and the stdio MCP server.

Key Contracts:
- `spill_repository` - the spill repository submodule
- `repositories` applies the same rule on every call, independent of call order

Implementation Location: `repositories` lives in `sdk/crates/bridge/domain/src/interfaces/mod.rs`,
inside the bridge domain crate. This keeps the behaviour of `repositories` explicit for every caller
in the bridge module.

Usage Patterns: Call `repositories` from the bridge services with already validated inputs and use
the result directly. This keeps the behaviour of `repositories` explicit for every caller in the
bridge module. The bridge module exposes the engine to coding agents through the command-line
interface and the stdio MCP server.

Design Principles: `repositories` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`repositories` explicit for every caller in the bridge module. The bridge module exposes the engine
to coding agents through the command-line interface and the stdio MCP server.

Related Modules: `spill_repository` - the spill repository submodule. This keeps the behaviour of
`repositories` explicit for every caller in the bridge module. The bridge module exposes the engine
to coding agents through the command-line interface and the stdio MCP server.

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

/*
Module Purpose: The `services` module declares `diagnostics_service`, `host_config_service`. It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the domain layer, which holds pure types and rules
and performs no I/O. Its submodules are `diagnostics_service`, `host_config_service`. This keeps the
behaviour of `services` explicit for every caller in the bridge module.

Contract Philosophy: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Key Contracts:
- `diagnostics_service` - the diagnostics service submodule
- `host_config_service` - the host config service submodule

Implementation Location: `services` lives in `sdk/crates/bridge/domain/src/interfaces/mod.rs`,
inside the bridge domain crate. This keeps the behaviour of `services` explicit for every caller in
the bridge module.

Usage Patterns: Call `services` from the bridge services with already validated inputs and use the
result directly. This keeps the behaviour of `services` explicit for every caller in the bridge
module. The bridge module exposes the engine to coding agents through the command-line interface and
the stdio MCP server.

Design Principles: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Related Modules: `diagnostics_service` - the diagnostics service submodule. `host_config_service` -
the host config service submodule. This keeps the behaviour of `services` explicit for every caller
in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod services;
