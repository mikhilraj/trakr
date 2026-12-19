/*
Module Title: Graph Application Impact Report Dto

Module Description: The `impact_report_dto` module holds `ImpactSymbol`, `AffectedTest`,
`ImpactReport`, `to_json`. It belongs to the graph module, which turns indexed definitions and
references into a weighted symbol graph that powers the ranked repo map and change impact reports.

DTOs Provided:
- `ImpactSymbol` - the impact symbol item
- `AffectedTest` - the affected test item
- `ImpactReport` - the impact report item
- `to_json` - the to json item

Domain Model Mapping: `impact_report_dto` has the domain model mapping expected of the graph
application layer and adds no special behaviour of its own. This keeps the behaviour of
`impact_report_dto` explicit for every caller in the graph module.

Serialization: `impact_report_dto` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`impact_report_dto` explicit for every caller in the graph module.

Validation:
- `impact_report_dto` performs no runtime validation; typed inputs carry every invariant
- `impact_report_dto` applies the same rule on every call, independent of call order

API Stability: `impact_report_dto` is public API of the graph application crate; changing its
signature is a breaking change for its callers within the workspace. This keeps the behaviour of
`impact_report_dto` explicit for every caller in the graph module.

Usage Context: Import items through the `impact_report_dto` path from the infrastructure and
presentation crates rather than reaching into private files. Add a new impact report dto item as its
own file under this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Graph context
Team: Engine maintainers

Related Modules:
- `ImpactSymbol` - the impact symbol item
- `AffectedTest` - the affected test item
- `ImpactReport` - the impact report item
- `to_json` - the to json item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod impact_report_dto;

/*
Module Title: Graph Application Repo Map Dto

Module Description: The `repo_map_dto` module holds `MapEntry`, `RepoMap`, `to_json`. It belongs to
the graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

DTOs Provided:
- `MapEntry` - the map entry item
- `RepoMap` - the repo map item
- `to_json` - the to json item

Domain Model Mapping: `repo_map_dto` has the domain model mapping expected of the graph application
layer and adds no special behaviour of its own. This keeps the behaviour of `repo_map_dto` explicit
for every caller in the graph module.

Serialization: `repo_map_dto` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of
`repo_map_dto` explicit for every caller in the graph module.

Validation:
- `repo_map_dto` performs no runtime validation; typed inputs carry every invariant
- `repo_map_dto` applies the same rule on every call, independent of call order

API Stability: `repo_map_dto` is public API of the graph application crate; changing its signature
is a breaking change for its callers within the workspace. This keeps the behaviour of
`repo_map_dto` explicit for every caller in the graph module.

Usage Context: Import items through the `repo_map_dto` path from the infrastructure and presentation
crates rather than reaching into private files. Add a new repo map dto item as its own file under
this module and declare it in its `mod.rs`.

Architecture Layer: Application layer
Bounded Context: Graph context
Team: Engine maintainers

Related Modules:
- `MapEntry` - the map entry item
- `RepoMap` - the repo map item
- `to_json` - the to json item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod repo_map_dto;
