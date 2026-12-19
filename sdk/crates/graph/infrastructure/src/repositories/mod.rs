/*
Purpose: The `sqlite_graph_repository` module holds `SqliteGraphRepository`, `open`. It belongs to
the graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git. It exports
`SqliteGraphRepository`, `open`. This keeps the behaviour of `sqlite_graph_repository` explicit for
every caller in the graph module.

Database Technology: `sqlite_graph_repository` has the database technology expected of the graph
infrastructure layer and adds no special behaviour of its own.

Implements:
- `SqliteGraphRepository` - the sqlite graph repository item
- `open` - the open item

Data Mapping: `sqlite_graph_repository` derives its result from its inputs; it does not convert
between a stored or wire form and domain values.

Contents:
- `SqliteGraphRepository` - the sqlite graph repository item
- `open` - the open item

Performance Considerations: The cost of each item in `sqlite_graph_repository` is stated on that
item.

Error Handling: `sqlite_graph_repository` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Transaction Management: `sqlite_graph_repository` opens no transaction itself; the repositories
behind its ports own any transaction.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `SqliteGraphRepository` - the sqlite graph repository item
- `open` - the open item

Related Modules:
- `SqliteGraphRepository` - the sqlite graph repository item
- `open` - the open item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod sqlite_graph_repository;
