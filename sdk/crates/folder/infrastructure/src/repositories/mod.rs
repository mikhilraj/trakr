/*
Purpose: The `sqlite_fold_repository` module holds `SqliteFoldRepository`, `open`. It belongs to the
folder module, which folds source files into token-budgeted outlines that an agent can expand back
to the exact original text. It sits in the infrastructure layer, which implements domain ports
against SQLite, the filesystem, tree-sitter and git. It exports `SqliteFoldRepository`, `open`. This
keeps the behaviour of `sqlite_fold_repository` explicit for every caller in the folder module.

Database Technology: `sqlite_fold_repository` has the database technology expected of the folder
infrastructure layer and adds no special behaviour of its own.

Implements:
- `SqliteFoldRepository` - the sqlite fold repository item
- `open` - the open item

Data Mapping: `sqlite_fold_repository` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Contents:
- `SqliteFoldRepository` - the sqlite fold repository item
- `open` - the open item

Performance Considerations: `sqlite_fold_repository` runs in constant time apart from the allocation
of the value it returns.

Error Handling: `sqlite_fold_repository` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Transaction Management: `sqlite_fold_repository` opens no transaction; it performs no persistence of
its own and works on values already loaded.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `SqliteFoldRepository` - the sqlite fold repository item
- `open` - the open item

Related Modules:
- `SqliteFoldRepository` - the sqlite fold repository item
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
pub mod sqlite_fold_repository;
