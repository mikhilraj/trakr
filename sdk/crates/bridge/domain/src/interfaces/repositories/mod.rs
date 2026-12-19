/*
Module Purpose: The `spill_repository` module holds `SpillPage`, `SpillRepository`. It belongs to
the bridge module, which exposes the engine to coding agents through the command-line interface and
the stdio MCP server. It sits in the domain layer, which holds pure types and rules and performs no
I/O. It exports `SpillPage`, `SpillRepository`. This keeps the behaviour of `spill_repository`
explicit for every caller in the bridge module.

Contract Philosophy: `spill_repository` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`spill_repository` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Key Contracts:
- `SpillPage` - the spill page item
- `SpillRepository` - the spill repository item

Implementation Location: `spill_repository` lives in
`sdk/crates/bridge/domain/src/interfaces/repositories/mod.rs`, inside the bridge domain crate. This
keeps the behaviour of `spill_repository` explicit for every caller in the bridge module.

Usage Patterns: Call `spill_repository` from the bridge services with already validated inputs and
use the result directly. This keeps the behaviour of `spill_repository` explicit for every caller in
the bridge module. The bridge module exposes the engine to coding agents through the command-line
interface and the stdio MCP server.

Design Principles: `spill_repository` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`spill_repository` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Related Modules: `SpillPage` - the spill page item. `SpillRepository` - the spill repository item.
This keeps the behaviour of `spill_repository` explicit for every caller in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod spill_repository;
