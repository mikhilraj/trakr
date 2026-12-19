/*
Module Title: Bridge Application Tool Args Validator

Module Description: Typed, strict access to a tool's JSON arguments. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the application layer, which orchestrates domain rules and ports into use
cases without touching storage directly.

Validators Provided:
- `ToolArgs` - the tool args item
- `new` - the new item
- `string` - the string item
- `required_string` - the required string item
- `usize` - the usize item
- `bool` - the bool item
- `strings` - the strings item
- `budget` - the budget item

Validation Contract:
- `tool_args_validator` performs no runtime validation; typed inputs carry every invariant

Error Shape: `tool_args_validator` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes. This keeps the behaviour of `tool_args_validator`
explicit for every caller in the bridge module.

Architecture Layer: Application layer
Bounded Context: Bridge context
Team: Engine maintainers

Related Modules:
- `ToolArgs` - the tool args item
- `new` - the new item
- `string` - the string item
- `required_string` - the required string item
- `usize` - the usize item
- `bool` - the bool item
- `strings` - the strings item
- `budget` - the budget item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod tool_args_validator;
