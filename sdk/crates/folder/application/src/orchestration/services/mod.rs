/*
Module Title: Folder Application Fold Application Service

Module Description: The `fold_application_service` module holds `FoldApplicationService`, `new`,
`fold`, `expand`. It belongs to the folder module, which folds source files into token-budgeted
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

Domain Coordination: `fold_application_service` reads its inputs, applies the folder rules in a
fixed order and returns the first decisive result, so the outcome depends only on the inputs. This
keeps the behaviour of `fold_application_service` explicit for every caller in the folder module.

Infrastructure Orchestration:
- `fold_application_service` gathers the fold application service items of the folder application
  crate under one path
- `fold_application_service` keeps each fold application service item in its own file so every item
  has one home

Transaction Management: `fold_application_service` opens no transaction; it performs no persistence
of its own and works on values already loaded. This keeps the behaviour of
`fold_application_service` explicit for every caller in the folder module.

Error Handling Strategy: `fold_application_service` itself has no failure mode; the operations that
use it return `Result` values with the engine error codes. This keeps the behaviour of
`fold_application_service` explicit for every caller in the folder module.

Input/Output Transformation: `fold_application_service` maps between the in-memory domain values and
their stored or wire form field by field, without losing information on a round trip.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing Support: `fold_application_service` needs no live service to test; tests build its inputs in
memory and compare the result directly. This keeps the behaviour of `fold_application_service`
explicit for every caller in the folder module.

Performance Characteristics: `fold_application_service` runs in constant time apart from the
allocation of the value it returns. No background threads or caches are created by this item. This
keeps the behaviour of `fold_application_service` explicit for every caller in the folder module.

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
