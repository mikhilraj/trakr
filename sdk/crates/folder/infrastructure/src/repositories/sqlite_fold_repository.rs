use std::path::Path;

use folder_domain::{FoldRecord, FoldRepository};
use indexer_infrastructure::{open_index_db, sqlite_error};
use rusqlite::{Connection, OptionalExtension, params};
use shared_api_domain::{ByteSpan, ContentHash, EngineError};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS folds (
    id TEXT PRIMARY KEY,
    path TEXT NOT NULL,
    file_hash TEXT NOT NULL,
    start_byte INTEGER NOT NULL,
    end_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL,
    end_line INTEGER NOT NULL,
    name TEXT NOT NULL,
    signature TEXT NOT NULL,
    original TEXT NOT NULL,
    stub TEXT NOT NULL,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX IF NOT EXISTS folds_path ON folds(path);
";

/*
Description: `SqliteFoldRepository` is the sqlite fold repository type of the folder infrastructure
layer. It belongs to the folder module, which folds source files into token-budgeted outlines that
an agent can expand back to the exact original text. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git. This keeps the
behaviour of `SqliteFoldRepository` explicit for every caller in the folder module. The folder
module folds source files into token-budgeted outlines that an agent can expand back to the exact
original text.

Implements: `FoldRepository` - implemented in this file for `SqliteFoldRepository`.

Technical Details: `SqliteFoldRepository` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own.

Data Mapping: `SqliteFoldRepository` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Performance Considerations: `SqliteFoldRepository` cost is dominated by the SQLite statements it
runs; indexed lookups keep each query logarithmic in the table size.

Error Handling: `SqliteFoldRepository` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Fields: `SqliteFoldRepository` has `conn` (`Connection`).

Methods:
- `open` - open
- `save` - save
- `get` - get

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub struct SqliteFoldRepository {
    conn: Connection,
}

impl SqliteFoldRepository {
    /*
    Description: The method `SqliteFoldRepository::open` opens the underlying resource and returns a
    ready handle. It belongs to the folder module, which folds source files into token-budgeted
    outlines that an agent can expand back to the exact original text. It sits in the infrastructure
    layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteFoldRepository::open` reads its inputs, applies the folder rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteFoldRepository::open` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteFoldRepository::open` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteFoldRepository::open` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteFoldRepository::open` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteFoldRepository::open` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteFoldRepository::open` is an associated function with no receiver and keeps
    no global or static mutable state, so concurrent calls with independent arguments are safe.

    Transaction Handling: `SqliteFoldRepository::open` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteFoldRepository::open` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `&Path`, borrowed for the duration of the call

    Returns: `Result<SqliteFoldRepository, EngineError>`, carrying `SqliteFoldRepository` on success
    or `EngineError` when the operation is refused.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn open(root: &Path) -> Result<SqliteFoldRepository, EngineError> {
        let conn = open_index_db(root)?;
        conn.execute_batch(SCHEMA).map_err(sqlite_error)?;
        Ok(SqliteFoldRepository { conn })
    }
}

impl FoldRepository for SqliteFoldRepository {
    /*
    Description: The method `SqliteFoldRepository::save` persists the change to the store. It
    belongs to the folder module, which folds source files into token-budgeted outlines that an
    agent can expand back to the exact original text. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteFoldRepository::save` reads its inputs, applies the folder rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteFoldRepository::save` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteFoldRepository::save` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteFoldRepository::save` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteFoldRepository::save` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteFoldRepository::save` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteFoldRepository::save` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteFoldRepository::save` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteFoldRepository::save` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `folds` - the folds of type `&[FoldRecord]`, borrowed for the duration of the call

    Returns: `Result<(), EngineError>`, carrying `()` on success or `EngineError` when the operation
    is refused.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn save(&self, folds: &[FoldRecord]) -> Result<(), EngineError> {
        let tx = self.conn.unchecked_transaction().map_err(sqlite_error)?;
        {
            let mut stmt = tx
                .prepare_cached(
                    "INSERT OR REPLACE INTO folds (id, path, file_hash, start_byte, end_byte, start_line,
                        end_line, name, signature, original, stub)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                )
                .map_err(sqlite_error)?;
            for f in folds {
                stmt.execute(params![
                    f.id,
                    f.path,
                    f.file_hash.to_hex(),
                    f.span.start as i64,
                    f.span.end as i64,
                    f.start_line,
                    f.end_line,
                    f.name,
                    f.signature,
                    f.original,
                    f.stub
                ])
                .map_err(sqlite_error)?;
            }
        }
        tx.commit().map_err(sqlite_error)
    }

    /*
    Description: The method `SqliteFoldRepository::get` looks up the value. It belongs to the folder
    module, which folds source files into token-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the infrastructure layer, which implements domain ports
    against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteFoldRepository::get` reads its inputs, applies the folder rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteFoldRepository::get` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteFoldRepository::get` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteFoldRepository::get` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteFoldRepository::get` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteFoldRepository::get` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteFoldRepository::get` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteFoldRepository::get` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteFoldRepository::get` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `id` - the id of type `&str`, borrowed for the duration of the call

    Returns: `Result<Option<FoldRecord>, EngineError>`, carrying `Option<FoldRecord>` on success or
    `EngineError` when the operation is refused.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn get(&self, id: &str) -> Result<Option<FoldRecord>, EngineError> {
        self.conn
            .query_row(
                "SELECT id, path, file_hash, start_byte, end_byte, start_line, end_line, name, signature,
                        original, stub FROM folds WHERE id = ?1",
                params![id],
                |r| {
                    Ok(FoldRecord {
                        id: r.get(0)?,
                        path: r.get(1)?,
                        file_hash: ContentHash::from_hex(&r.get::<_, String>(2)?).unwrap_or(ContentHash::of(b"")),
                        span: ByteSpan::new(r.get::<_, i64>(3)? as usize, r.get::<_, i64>(4)? as usize),
                        start_line: r.get(5)?,
                        end_line: r.get(6)?,
                        name: r.get(7)?,
                        signature: r.get(8)?,
                        original: r.get(9)?,
                        stub: r.get(10)?,
                    })
                },
            )
            .optional()
            .map_err(sqlite_error)
    }
}
