/*
Module Title: Indexer Domain Source File

Module Description: The `source_file` module holds `SourceFile`. It belongs to the indexer module,
which walks the workspace, parses supported source files with tree-sitter and records their symbols
and references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Domain Responsibility:
- `source_file` gathers the source file items of the indexer domain crate under one path
- `source_file` keeps each source file item in its own file so every item has one home

Key Entities:
- `SourceFile` - the source file item
- `source_file` applies the same rule on every call, independent of call order

Belongs To Aggregate: The source file aggregate

Business Rules:
- items under `source_file` depend only on the layers below the domain layer
- each file under `source_file` holds one primary item named after the file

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
pub mod source_file;

/*
Module Title: Indexer Domain Symbol

Module Description: The `symbol` module holds `Symbol`. It belongs to the indexer module, which
walks the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Domain Responsibility:
- `symbol` gathers the symbol items of the indexer domain crate under one path
- `symbol` keeps each symbol item in its own file so every item has one home

Key Entities:
- `Symbol` - the symbol item
- `symbol` applies the same rule on every call, independent of call order

Belongs To Aggregate: The symbol aggregate

Business Rules:
- items under `symbol` depend only on the layers below the domain layer
- each file under `symbol` holds one primary item named after the file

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
pub mod symbol;
