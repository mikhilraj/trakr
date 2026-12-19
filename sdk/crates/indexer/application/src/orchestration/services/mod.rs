/*
Module Title: Indexer Application Index Application Service

Module Description: The `index_application_service` module holds `IndexApplicationService`, `new`,
`index`, `search`, `stats`, `require_index`. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the application layer, which orchestrates domain rules and ports into
use cases without touching storage directly.

Use Cases Provided:
- `IndexApplicationService` - the index application service item
- `new` - the new item
- `index` - the index item
- `search` - the search item
- `stats` - the stats item
- `require_index` - the require index item

Facade Companion: `index_application_service` has the facade companion expected of the indexer
application layer and adds no special behaviour of its own. This keeps the behaviour of
`index_application_service` explicit for every caller in the indexer module.

Domain Coordination: `index_application_service` combines its inputs with the state read through its
ports or handles, so results depend on that state as well as on the inputs. This keeps the behaviour
of `index_application_service` explicit for every caller in the indexer module.

Infrastructure Orchestration:
- `index_application_service` gathers the index application service items of the indexer application
  crate under one path
- `index_application_service` keeps each index application service item in its own file so every
  item has one home

Transaction Management: `index_application_service` opens no transaction itself; the repositories
behind its ports own any transaction. This keeps the behaviour of `index_application_service`
explicit for every caller in the indexer module.

Error Handling Strategy: `index_application_service` itself has no failure mode; the operations that
use it return `Result` values with the engine error codes. This keeps the behaviour of
`index_application_service` explicit for every caller in the indexer module.

Input/Output Transformation: `index_application_service` derives its result from its inputs; it does
not convert between a stored or wire form and domain values.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing Support: `index_application_service` needs no network service; tests drive it against a
temporary directory or in-memory port implementations. This keeps the behaviour of
`index_application_service` explicit for every caller in the indexer module.

Performance Characteristics: The cost of each item in `index_application_service` is stated on that
item. No background threads or caches are created by this item. This keeps the behaviour of
`index_application_service` explicit for every caller in the indexer module.

Architecture Layer: Application layer
Bounded Context: Indexer context
Team: Engine maintainers

Related Modules:
- `IndexApplicationService` - the index application service item
- `new` - the new item
- `index` - the index item
- `search` - the search item
- `stats` - the stats item
- `require_index` - the require index item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod index_application_service;
