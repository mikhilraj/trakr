/*
Module Title: Bridge Application Services

Module Description: The `services` module declares `engine_application_service`,
`host_setup_application_service`, `spill_application_service`. It belongs to the bridge module,
which exposes the engine to coding agents through the command-line interface and the stdio MCP
server. It sits in the application layer, which orchestrates domain rules and ports into use cases
without touching storage directly.

Handlers Provided:
- `engine_application_service` - the engine application service submodule
- `host_setup_application_service` - the host setup application service submodule
- `spill_application_service` - the spill application service submodule

Handler Naming:
- `services` gathers the services items of the bridge application crate under one path
- `services` keeps each services item in its own file so every item has one home

Service Dependencies:
- `engine_application_service` - the engine application service submodule
- `host_setup_application_service` - the host setup application service submodule
- `spill_application_service` - the spill application service submodule
- `services` applies the same rule on every call, independent of call order

Online-Only Handlers:
- `services` gathers the services items of the bridge application crate under one path
- `services` keeps each services item in its own file so every item has one home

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
pub mod services;
