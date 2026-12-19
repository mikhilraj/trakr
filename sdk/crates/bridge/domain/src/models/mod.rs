/*
Module Title: Bridge Domain Aggregates

Module Description: The `aggregates` module declares `host_config`. It belongs to the bridge module,
which exposes the engine to coding agents through the command-line interface and the stdio MCP
server. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Domain Responsibility:
- `aggregates` gathers the aggregates items of the bridge domain crate under one path
- `aggregates` keeps each aggregates item in its own file so every item has one home

Key Aggregates:
- `host_config` - the host config submodule
- `aggregates` applies the same rule on every call, independent of call order

Business Rules:
- items under `aggregates` depend only on the layers below the domain layer
- each file under `aggregates` holds one primary item named after the file

Architecture Layer: Domain layer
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
pub mod aggregates;

/*
Module Title: Bridge Domain Entities

Module Description: The `entities` module declares `spill_record`. It belongs to the bridge module,
which exposes the engine to coding agents through the command-line interface and the stdio MCP
server. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Domain Responsibility:
- `entities` gathers the entities items of the bridge domain crate under one path
- `entities` keeps each entities item in its own file so every item has one home

Key Aggregates:
- `spill_record` - the spill record submodule
- `entities` applies the same rule on every call, independent of call order

Business Rules:
- items under `entities` depend only on the layers below the domain layer
- each file under `entities` holds one primary item named after the file

Architecture Layer: Domain layer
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
pub mod entities;

/*
Module Title: Bridge Domain Value Objects

Module Description: The `value_objects` module declares `diagnostic_check`, `host_kind`,
`server_launch`, `spill_hit`. It belongs to the bridge module, which exposes the engine to coding
agents through the command-line interface and the stdio MCP server. It sits in the domain layer,
which holds pure types and rules and performs no I/O.

Domain Responsibility:
- `value_objects` gathers the value objects items of the bridge domain crate under one path
- `value_objects` keeps each value objects item in its own file so every item has one home

Key Aggregates:
- `diagnostic_check` - the diagnostic check submodule
- `host_kind` - the host kind submodule
- `server_launch` - the server launch submodule
- `spill_hit` - the spill hit submodule

Business Rules:
- items under `value_objects` depend only on the layers below the domain layer
- each file under `value_objects` holds one primary item named after the file

Architecture Layer: Domain layer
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
pub mod value_objects;
