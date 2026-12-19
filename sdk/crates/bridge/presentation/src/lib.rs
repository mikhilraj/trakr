//! Bridge presentation layer: the command-line interface and the stdio MCP server.

/*
Purpose: The `exports` module declares `cli_api`, `mcp_server_api`. It belongs to the bridge module,
which exposes the engine to coding agents through the command-line interface and the stdio MCP
server. It sits in the presentation layer, which turns CLI arguments and MCP messages into engine
calls and renders the results. Its submodules are `cli_api`, `mcp_server_api`. This keeps the
behaviour of `exports` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Crate: `exports` lives in `sdk/crates/bridge/presentation/src/lib.rs`, inside the bridge
presentation crate. This keeps the behaviour of `exports` explicit for every caller in the bridge
module.

Symbols:
- `cli_api` - the cli api submodule
- `mcp_server_api` - the mcp server api submodule

ABI Sections:
- `exports` gathers the exports items of the bridge presentation crate under one path
- `exports` keeps each exports item in its own file so every item has one home

Handle Parameter: `exports` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system. This keeps the behaviour of `exports`
explicit for every caller in the bridge module.

Status Type: `exports` has the status type expected of the bridge presentation layer and adds no
special behaviour of its own. This keeps the behaviour of `exports` explicit for every caller in the
bridge module.

Buffers:
- `exports` gathers the exports items of the bridge presentation crate under one path
- `exports` keeps each exports item in its own file so every item has one home

Callbacks: `exports` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `exports` explicit
for every caller in the bridge module.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules. This keeps the behaviour of `exports`
explicit for every caller in the bridge module.

Error Detail: `exports` has the error detail expected of the bridge presentation layer and adds no
special behaviour of its own. This keeps the behaviour of `exports` explicit for every caller in the
bridge module.

Panic Safety: `exports` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on any
input; a panic in a caller leaves this value in a consistent state.

Dependencies:
- `cli_api` - the cli api submodule
- `mcp_server_api` - the mcp server api submodule

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod exports;

pub use exports::cli_api::{EngineFactory, run, run_with};
pub use exports::mcp_server_api::{handle_line, serve};
