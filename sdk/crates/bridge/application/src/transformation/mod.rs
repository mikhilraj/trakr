/*
Module Title: Bridge Application Validators

Module Description: The `validators` module declares `tool_args_validator`. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the application layer, which orchestrates domain rules and ports into use
cases without touching storage directly.

Mappers Provided:
- `tool_args_validator` - the tool args validator submodule

Mapping Directions:
- `validators` gathers the validators items of the bridge application crate under one path
- `validators` keeps each validators item in its own file so every item has one home

Transformation Strategy: `validators` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`validators` explicit for every caller in the bridge module.

Error Handling: `validators` itself has no failure mode; the operations that use it return `Result`
values with the engine error codes. This keeps the behaviour of `validators` explicit for every
caller in the bridge module.

Performance: `validators` runs in constant time apart from the allocation of the value it returns.
No background threads or caches are created by this item.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing: `validators` needs no live service to test; tests build its inputs in memory and compare
the result directly. This keeps the behaviour of `validators` explicit for every caller in the
bridge module.

Architecture Layer: Application layer
Bounded Context: Bridge context
Team: Engine maintainers

Related Modules:
- `tool_args_validator` - the tool args validator submodule

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod validators;
