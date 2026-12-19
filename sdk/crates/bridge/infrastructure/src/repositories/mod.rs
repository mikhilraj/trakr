/*
Purpose: The `sqlite_spill_repository` module holds `SqliteSpillRepository`, `open`. It belongs to
the bridge module, which exposes the engine to coding agents through the command-line interface and
the stdio MCP server. It sits in the infrastructure layer, which implements domain ports against
SQLite, the filesystem, tree-sitter and git. It exports `SqliteSpillRepository`, `open`. This keeps
the behaviour of `sqlite_spill_repository` explicit for every caller in the bridge module.

Database Technology: `sqlite_spill_repository` has the database technology expected of the bridge
infrastructure layer and adds no special behaviour of its own.

Implements:
- `SqliteSpillRepository` - the sqlite spill repository item
- `open` - the open item

Data Mapping: `sqlite_spill_repository` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Contents:
- `SqliteSpillRepository` - the sqlite spill repository item
- `open` - the open item

Performance Considerations: `sqlite_spill_repository` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `sqlite_spill_repository` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Transaction Management: `sqlite_spill_repository` opens no transaction; it performs no persistence
of its own and works on values already loaded.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `SqliteSpillRepository` - the sqlite spill repository item
- `open` - the open item

Related Modules:
- `SqliteSpillRepository` - the sqlite spill repository item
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
pub mod sqlite_spill_repository;
