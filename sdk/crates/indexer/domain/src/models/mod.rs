/*
Module Title: Indexer Domain Entities

Module Description: The `entities` module declares `source_file`, `symbol`. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Domain Responsibility:
- `entities` gathers the entities items of the indexer domain crate under one path
- `entities` keeps each entities item in its own file so every item has one home

Key Aggregates:
- `source_file` - the source file submodule
- `symbol` - the symbol submodule

Business Rules:
- items under `entities` depend only on the layers below the domain layer
- each file under `entities` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Indexer context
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
Module Title: Indexer Domain Value Objects

Module Description: The `value_objects` module declares `file_extract`, `index_stats`, `reference`,
`search_hit`, `walked_file`. It belongs to the indexer module, which walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.

Domain Responsibility:
- `value_objects` gathers the value objects items of the indexer domain crate under one path
- `value_objects` keeps each value objects item in its own file so every item has one home

Key Aggregates:
- `file_extract` - the file extract submodule
- `index_stats` - the index stats submodule
- `reference` - the reference submodule
- `search_hit` - the search hit submodule
- `walked_file` - the walked file submodule

Business Rules:
- items under `value_objects` depend only on the layers below the domain layer
- each file under `value_objects` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Indexer context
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
