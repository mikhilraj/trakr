/*
Module Title: Bridge Application Engine Application Service

Module Description: The engine facade - one entry point per MCP tool, shared by the CLI. It belongs
to the bridge module, which exposes the engine to coding agents through the command-line interface
and the stdio MCP server. It sits in the application layer, which orchestrates domain rules and
ports into use cases without touching storage directly.

Use Cases Provided:
- `EngineParts` - the engine parts item
- `Engine` - the engine item
- `new` - the new item
- `root` - the root item
- `tool_catalog` - the tool catalog item
- `call_tool` - the call tool item
- `connect` - the connect item
- `doctor` - the doctor item

Facade Companion: `engine_application_service` has the facade companion expected of the bridge
application layer and adds no special behaviour of its own. This keeps the behaviour of
`engine_application_service` explicit for every caller in the bridge module.

Domain Coordination: `engine_application_service` reads its inputs, applies the bridge rules in a
fixed order and returns the first decisive result, so the outcome depends only on the inputs. This
keeps the behaviour of `engine_application_service` explicit for every caller in the bridge module.

Infrastructure Orchestration:
- `engine_application_service` gathers the engine application service items of the bridge
  application crate under one path
- `engine_application_service` keeps each engine application service item in its own file so every
  item has one home

Transaction Management: `engine_application_service` opens no transaction; it performs no
persistence of its own and works on values already loaded. This keeps the behaviour of
`engine_application_service` explicit for every caller in the bridge module.

Error Handling Strategy: `engine_application_service` itself has no failure mode; the operations
that use it return `Result` values with the engine error codes. This keeps the behaviour of
`engine_application_service` explicit for every caller in the bridge module.

Input/Output Transformation: `engine_application_service` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing Support: `engine_application_service` needs no live service to test; tests build its inputs
in memory and compare the result directly. This keeps the behaviour of `engine_application_service`
explicit for every caller in the bridge module.

Performance Characteristics: `engine_application_service` runs in constant time apart from the
allocation of the value it returns. No background threads or caches are created by this item. This
keeps the behaviour of `engine_application_service` explicit for every caller in the bridge module.

Architecture Layer: Application layer
Bounded Context: Bridge context
Team: Engine maintainers

Related Modules:
- `it` - a crate this file imports
- `EngineParts` - the engine parts item
- `Engine` - the engine item
- `new` - the new item
- `root` - the root item
- `tool_catalog` - the tool catalog item
- `call_tool` - the call tool item
- `connect` - the connect item
- `doctor` - the doctor item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod engine_application_service;

/*
Module Title: Bridge Application Host Setup Application Service

Module Description: The `host_setup_application_service` module holds `HostSetupApplicationService`,
`new`, `connect`, `doctor`. It belongs to the bridge module, which exposes the engine to coding
agents through the command-line interface and the stdio MCP server. It sits in the application
layer, which orchestrates domain rules and ports into use cases without touching storage directly.

Use Cases Provided:
- `HostSetupApplicationService` - the host setup application service item
- `new` - the new item
- `connect` - the connect item
- `doctor` - the doctor item

Facade Companion: `host_setup_application_service` has the facade companion expected of the bridge
application layer and adds no special behaviour of its own. This keeps the behaviour of
`host_setup_application_service` explicit for every caller in the bridge module.

Domain Coordination: `host_setup_application_service` reads its inputs, applies the bridge rules in
a fixed order and returns the first decisive result, so the outcome depends only on the inputs. This
keeps the behaviour of `host_setup_application_service` explicit for every caller in the bridge
module.

Infrastructure Orchestration:
- `host_setup_application_service` gathers the host setup application service items of the bridge
  application crate under one path
- `host_setup_application_service` keeps each host setup application service item in its own file so
  every item has one home

Transaction Management: `host_setup_application_service` opens no transaction; it performs no
persistence of its own and works on values already loaded. This keeps the behaviour of
`host_setup_application_service` explicit for every caller in the bridge module.

Error Handling Strategy: `host_setup_application_service` itself has no failure mode; the operations
that use it return `Result` values with the engine error codes. This keeps the behaviour of
`host_setup_application_service` explicit for every caller in the bridge module.

Input/Output Transformation: `host_setup_application_service` maps between the in-memory domain
values and their stored or wire form field by field, without losing information on a round trip.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing Support: `host_setup_application_service` needs no live service to test; tests build its
inputs in memory and compare the result directly. This keeps the behaviour of
`host_setup_application_service` explicit for every caller in the bridge module.

Performance Characteristics: `host_setup_application_service` runs in constant time apart from the
allocation of the value it returns. No background threads or caches are created by this item. This
keeps the behaviour of `host_setup_application_service` explicit for every caller in the bridge
module.

Architecture Layer: Application layer
Bounded Context: Bridge context
Team: Engine maintainers

Related Modules:
- `it` - a crate this file imports
- `HostSetupApplicationService` - the host setup application service item
- `new` - the new item
- `connect` - the connect item
- `doctor` - the doctor item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod host_setup_application_service;

/*
Module Title: Bridge Application Spill Application Service

Module Description: The `spill_application_service` module holds `SpillApplicationService`, `new`,
`spill`, `search`. It belongs to the bridge module, which exposes the engine to coding agents
through the command-line interface and the stdio MCP server. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Use Cases Provided:
- `SpillApplicationService` - the spill application service item
- `new` - the new item
- `spill` - the spill item
- `search` - the search item

Facade Companion: `spill_application_service` has the facade companion expected of the bridge
application layer and adds no special behaviour of its own. This keeps the behaviour of
`spill_application_service` explicit for every caller in the bridge module.

Domain Coordination: `spill_application_service` reads its inputs, applies the bridge rules in a
fixed order and returns the first decisive result, so the outcome depends only on the inputs. This
keeps the behaviour of `spill_application_service` explicit for every caller in the bridge module.

Infrastructure Orchestration:
- `spill_application_service` gathers the spill application service items of the bridge application
  crate under one path
- `spill_application_service` keeps each spill application service item in its own file so every
  item has one home

Transaction Management: `spill_application_service` opens no transaction; it performs no persistence
of its own and works on values already loaded. This keeps the behaviour of
`spill_application_service` explicit for every caller in the bridge module.

Error Handling Strategy: `spill_application_service` itself has no failure mode; the operations that
use it return `Result` values with the engine error codes. This keeps the behaviour of
`spill_application_service` explicit for every caller in the bridge module.

Input/Output Transformation: `spill_application_service` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing Support: `spill_application_service` needs no live service to test; tests build its inputs
in memory and compare the result directly. This keeps the behaviour of `spill_application_service`
explicit for every caller in the bridge module.

Performance Characteristics: `spill_application_service` runs in constant time apart from the
allocation of the value it returns. No background threads or caches are created by this item. This
keeps the behaviour of `spill_application_service` explicit for every caller in the bridge module.

Architecture Layer: Application layer
Bounded Context: Bridge context
Team: Engine maintainers

Related Modules:
- `SpillApplicationService` - the spill application service item
- `new` - the new item
- `spill` - the spill item
- `search` - the search item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod spill_application_service;
