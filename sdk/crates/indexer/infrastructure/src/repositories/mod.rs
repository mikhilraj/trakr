/*
Purpose: The per-repository SQLite database (`<root>/<STATE_DIR>/index.db`) and the symbol graph
tables with their FTS5 index. Other modules add their own tables to the same file. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Database Technology: `sqlite_index_repository` has the database technology expected of the indexer
infrastructure layer and adds no special behaviour of its own.

Implements:
- `sqlite_error` - the sqlite error item
- `open_index_db` - the open index db item
- `fts_query` - the fts query item
- `SqliteIndexRepository` - the sqlite index repository item
- `open` - the open item

Data Mapping: `sqlite_index_repository` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Contents:
- `sqlite_error` - the sqlite error item
- `open_index_db` - the open index db item
- `fts_query` - the fts query item
- `SqliteIndexRepository` - the sqlite index repository item
- `open` - the open item

Performance Considerations: `sqlite_index_repository` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `sqlite_index_repository` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Transaction Management: `sqlite_index_repository` opens no transaction; it performs no persistence
of its own and works on values already loaded.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `sqlite_error` - the sqlite error item
- `open_index_db` - the open index db item
- `fts_query` - the fts query item
- `SqliteIndexRepository` - the sqlite index repository item
- `open` - the open item

Related Modules:
- `sqlite_error` - the sqlite error item
- `open_index_db` - the open index db item
- `fts_query` - the fts query item
- `SqliteIndexRepository` - the sqlite index repository item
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
pub mod sqlite_index_repository;
