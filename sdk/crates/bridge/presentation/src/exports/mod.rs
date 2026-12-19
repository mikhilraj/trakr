/*
Purpose: The command-line interface. Every command maps onto the same engine call as its MCP tool.
It belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and
MCP messages into engine calls and renders the results. It exports `EngineFactory`, `run`,
`run_with`. This keeps the behaviour of `cli_api` explicit for every caller in the bridge module.
The bridge module exposes the engine to coding agents through the command-line interface and the
stdio MCP server.

Exported Objects:
- `EngineFactory` - the engine factory item
- `run` - the run item
- `run_with` - the run with item

Foreign Surface: `cli_api` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `cli_api` explicit
for every caller in the bridge module.

Dispatch Classes:
- `cli_api` gathers the cli api items of the bridge presentation crate under one path
- `cli_api` keeps each cli api item in its own file so every item has one home

Contents:
- `EngineFactory` - the engine factory item
- `run` - the run item
- `run_with` - the run with item

Performance Considerations: `cli_api` runs in constant time apart from the allocation of the value
it returns. No background threads or caches are created by this item. This keeps the behaviour of
`cli_api` explicit for every caller in the bridge module.

Error Handling: `cli_api` itself has no failure mode; the operations that use it return `Result`
values with the engine error codes. This keeps the behaviour of `cli_api` explicit for every caller
in the bridge module.

Panic Safety: `cli_api` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on any
input; a panic in a caller leaves this value in a consistent state.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules. This keeps the behaviour of `cli_api`
explicit for every caller in the bridge module.

Dependencies:
- `EngineFactory` - the engine factory item
- `run` - the run item
- `run_with` - the run with item

Related Modules:
- `EngineFactory` - the engine factory item
- `run` - the run item
- `run_with` - the run with item

Architecture Layer: Presentation layer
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
pub mod cli_api;

/*
Purpose: The stdio MCP server - newline-delimited JSON-RPC 2.0 on stdin/stdout. Logs go to stderr
only; stdout carries protocol messages exclusively. It belongs to the bridge module, which exposes
the engine to coding agents through the command-line interface and the stdio MCP server. It sits in
the presentation layer, which turns CLI arguments and MCP messages into engine calls and renders the
results. It exports `serve`, `handle_line`. This keeps the behaviour of `mcp_server_api` explicit
for every caller in the bridge module. The bridge module exposes the engine to coding agents through
the command-line interface and the stdio MCP server.

Exported Objects:
- `serve` - the serve item
- `handle_line` - the handle line item

Foreign Surface: `mcp_server_api` is plain Rust with no platform-specific code and no foreign
interface; it behaves the same on every supported operating system. This keeps the behaviour of
`mcp_server_api` explicit for every caller in the bridge module.

Dispatch Classes:
- `mcp_server_api` gathers the mcp server api items of the bridge presentation crate under one path
- `mcp_server_api` keeps each mcp server api item in its own file so every item has one home

Contents:
- `serve` - the serve item
- `handle_line` - the handle line item

Performance Considerations: `mcp_server_api` runs in constant time apart from the allocation of the
value it returns. No background threads or caches are created by this item. This keeps the behaviour
of `mcp_server_api` explicit for every caller in the bridge module.

Error Handling: `mcp_server_api` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes. This keeps the behaviour of `mcp_server_api` explicit
for every caller in the bridge module.

Panic Safety: `mcp_server_api` contains no `unwrap`, `expect` or panicking macro, so it cannot panic
on any input; a panic in a caller leaves this value in a consistent state.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules. This keeps the behaviour of
`mcp_server_api` explicit for every caller in the bridge module.

Dependencies:
- `serve` - the serve item
- `handle_line` - the handle line item

Related Modules:
- `serve` - the serve item
- `handle_line` - the handle line item

Architecture Layer: Presentation layer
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
pub mod mcp_server_api;
