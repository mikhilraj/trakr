/*
Module Title: Folder Application Fold Application Service

Module Description: The `fold_application_service` module holds `FoldApplicationService`, `new`,
`fold`, `expand`. It belongs to the folder module, which folds source files into byte-budgeted
outlines that an agent can expand back to the exact original text. It sits in the application layer,
which orchestrates domain rules and ports into use cases without touching storage directly.

Use Cases Provided:
- `FoldApplicationService` - the fold application service item
- `new` - the new item
- `fold` - the fold item
- `expand` - the expand item

Facade Companion: `fold_application_service` has the facade companion expected of the folder
application layer and adds no special behaviour of its own. This keeps the behaviour of
`fold_application_service` explicit for every caller in the folder module.

Domain Coordination: `fold_application_service` combines its inputs with the state read through its
ports or handles, so results depend on that state as well as on the inputs. This keeps the behaviour
of `fold_application_service` explicit for every caller in the folder module.

Infrastructure Orchestration:
- `fold_application_service` gathers the fold application service items of the folder application
  crate under one path
- `fold_application_service` keeps each fold application service item in its own file so every item
  has one home

Transaction Management: `fold_application_service` opens no transaction itself; the repositories
behind its ports own any transaction. This keeps the behaviour of `fold_application_service`
explicit for every caller in the folder module.

Error Handling Strategy: `fold_application_service` itself has no failure mode; the operations that
use it return `Result` values with the engine error codes. This keeps the behaviour of
`fold_application_service` explicit for every caller in the folder module.

Input/Output Transformation: `fold_application_service` derives its result from its inputs; it does
not convert between a stored or wire form and domain values.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing Support: `fold_application_service` needs no network service; tests drive it against a
temporary directory or in-memory port implementations. This keeps the behaviour of
`fold_application_service` explicit for every caller in the folder module.

Performance Characteristics: The cost of each item in `fold_application_service` is stated on that
item. No background threads or caches are created by this item. This keeps the behaviour of
`fold_application_service` explicit for every caller in the folder module.

Architecture Layer: Application layer
Bounded Context: Folder context
Team: Engine maintainers

Related Modules:
- `FoldApplicationService` - the fold application service item
- `new` - the new item
- `fold` - the fold item
- `expand` - the expand item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod fold_application_service;
