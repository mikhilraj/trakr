/*
Module Title: Graph Domain Aggregates

Module Description: The `aggregates` module declares `symbol_graph`. It belongs to the graph module,
which turns indexed definitions and references into a weighted symbol graph that powers the ranked
repo map and change impact reports.

Domain Responsibility:
- `aggregates` gathers the aggregates items of the graph domain crate under one path
- `aggregates` keeps each aggregates item in its own file so every item has one home

Key Aggregates:
- `symbol_graph` - the symbol graph submodule
- `aggregates` applies the same rule on every call, independent of call order

Business Rules:
- items under `aggregates` depend only on the layers below the domain layer
- each file under `aggregates` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Graph context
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
Module Title: Graph Domain Value Objects

Module Description: The `value_objects` module declares `diff_spec`, `file_change`. It belongs to
the graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Domain Responsibility:
- `value_objects` gathers the value objects items of the graph domain crate under one path
- `value_objects` keeps each value objects item in its own file so every item has one home

Key Aggregates:
- `diff_spec` - the diff spec submodule
- `file_change` - the file change submodule

Business Rules:
- items under `value_objects` depend only on the layers below the domain layer
- each file under `value_objects` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Graph context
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
