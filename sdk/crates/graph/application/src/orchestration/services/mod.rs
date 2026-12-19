/*
Module Title: Graph Application Impact Application Service

Module Description: The `impact_application_service` module holds `ImpactApplicationService`, `new`,
`impact`. It belongs to the graph module, which turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
application layer, which orchestrates domain rules and ports into use cases without touching storage
directly.

Use Cases Provided:
- `ImpactApplicationService` - the impact application service item
- `new` - the new item
- `impact` - the impact item

Facade Companion: `impact_application_service` has the facade companion expected of the graph
application layer and adds no special behaviour of its own. This keeps the behaviour of
`impact_application_service` explicit for every caller in the graph module.

Domain Coordination: `impact_application_service` reads its inputs, applies the graph rules in a
fixed order and returns the first decisive result, so the outcome depends only on the inputs. This
keeps the behaviour of `impact_application_service` explicit for every caller in the graph module.

Infrastructure Orchestration:
- `impact_application_service` gathers the impact application service items of the graph application
  crate under one path
- `impact_application_service` keeps each impact application service item in its own file so every
  item has one home

Transaction Management: `impact_application_service` opens no transaction; it performs no
persistence of its own and works on values already loaded. This keeps the behaviour of
`impact_application_service` explicit for every caller in the graph module.

Error Handling Strategy: `impact_application_service` itself has no failure mode; the operations
that use it return `Result` values with the engine error codes. This keeps the behaviour of
`impact_application_service` explicit for every caller in the graph module.

Input/Output Transformation: `impact_application_service` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing Support: `impact_application_service` needs no live service to test; tests build its inputs
in memory and compare the result directly. This keeps the behaviour of `impact_application_service`
explicit for every caller in the graph module.

Performance Characteristics: `impact_application_service` runs in constant time apart from the
allocation of the value it returns. No background threads or caches are created by this item. This
keeps the behaviour of `impact_application_service` explicit for every caller in the graph module.

Architecture Layer: Application layer
Bounded Context: Graph context
Team: Engine maintainers

Related Modules:
- `ImpactApplicationService` - the impact application service item
- `new` - the new item
- `impact` - the impact item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod impact_application_service;

/*
Module Title: Graph Application Repo Map Application Service

Module Description: The `repo_map_application_service` module holds `RepoMapApplicationService`,
`new`, `repo_map`. It belongs to the graph module, which turns indexed definitions and references
into a weighted symbol graph that powers the ranked repo map and change impact reports. It sits in
the application layer, which orchestrates domain rules and ports into use cases without touching
storage directly.

Use Cases Provided:
- `RepoMapApplicationService` - the repo map application service item
- `new` - the new item
- `repo_map` - the repo map item

Facade Companion: `repo_map_application_service` has the facade companion expected of the graph
application layer and adds no special behaviour of its own. This keeps the behaviour of
`repo_map_application_service` explicit for every caller in the graph module.

Domain Coordination: `repo_map_application_service` reads its inputs, applies the graph rules in a
fixed order and returns the first decisive result, so the outcome depends only on the inputs. This
keeps the behaviour of `repo_map_application_service` explicit for every caller in the graph module.

Infrastructure Orchestration:
- `repo_map_application_service` gathers the repo map application service items of the graph
  application crate under one path
- `repo_map_application_service` keeps each repo map application service item in its own file so
  every item has one home

Transaction Management: `repo_map_application_service` opens no transaction; it performs no
persistence of its own and works on values already loaded. This keeps the behaviour of
`repo_map_application_service` explicit for every caller in the graph module.

Error Handling Strategy: `repo_map_application_service` itself has no failure mode; the operations
that use it return `Result` values with the engine error codes. This keeps the behaviour of
`repo_map_application_service` explicit for every caller in the graph module.

Input/Output Transformation: `repo_map_application_service` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Testing Support: `repo_map_application_service` needs no live service to test; tests build its
inputs in memory and compare the result directly. This keeps the behaviour of
`repo_map_application_service` explicit for every caller in the graph module.

Performance Characteristics: `repo_map_application_service` runs in constant time apart from the
allocation of the value it returns. No background threads or caches are created by this item. This
keeps the behaviour of `repo_map_application_service` explicit for every caller in the graph module.

Architecture Layer: Application layer
Bounded Context: Graph context
Team: Engine maintainers

Related Modules:
- `RepoMapApplicationService` - the repo map application service item
- `new` - the new item
- `repo_map` - the repo map item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod repo_map_application_service;
