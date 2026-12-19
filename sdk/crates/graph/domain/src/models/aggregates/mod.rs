/*
Module Title: Graph Domain Symbol Graph

Module Description: The symbol graph - definitions as nodes, by-name references resolved into
weighted edges. It belongs to the graph module, which turns indexed definitions and references into
a weighted symbol graph that powers the ranked repo map and change impact reports.

Domain Responsibility:
- `symbol_graph` gathers the symbol graph items of the graph domain crate under one path
- `symbol_graph` keeps each symbol graph item in its own file so every item has one home

Key Aggregates:
- `GraphNode` - the graph node item
- `RawReference` - the raw reference item
- `SymbolGraph` - the symbol graph item
- `build` - the build item
- `nodes` - the nodes item
- `len` - the len item
- `is_empty` - the is empty item
- `find_by_name` - the find by name item
- `nodes_in_file` - the nodes in file item
- `callers_of` - the callers of item

Business Rules:
- items under `symbol_graph` depend only on the layers below the domain layer
- each file under `symbol_graph` holds one primary item named after the file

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
pub mod symbol_graph;
