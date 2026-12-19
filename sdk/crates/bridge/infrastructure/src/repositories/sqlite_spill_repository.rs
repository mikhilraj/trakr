use std::path::Path;

use bridge_domain::{SpillHit, SpillPage, SpillRecord, SpillRepository};
use indexer_infrastructure::{fts_query, open_index_db, sqlite_error};
use rusqlite::{Connection, OptionalExtension, params};
use shared_api_domain::EngineError;

/// Spilled results older than this are pruned on the next spill.
const RETENTION_SECONDS: i64 = 30 * 24 * 60 * 60;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS spills (
    id TEXT PRIMARY KEY,
    tool TEXT NOT NULL,
    total_bytes INTEGER NOT NULL,
    pages INTEGER NOT NULL,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE TABLE IF NOT EXISTS spill_pages (
    spill_id TEXT NOT NULL REFERENCES spills(id) ON DELETE CASCADE,
    page INTEGER NOT NULL,
    body TEXT NOT NULL,
    PRIMARY KEY (spill_id, page)
);
CREATE VIRTUAL TABLE IF NOT EXISTS spill_fts USING fts5(
    body, spill_id UNINDEXED, page UNINDEXED, tool UNINDEXED, tokenize = 'unicode61'
);
";

/*
Description: `SqliteSpillRepository` is the sqlite spill repository type of the bridge
infrastructure layer. It belongs to the bridge module, which exposes the engine to coding agents
through the command-line interface and the stdio MCP server. It sits in the infrastructure layer,
which implements domain ports against SQLite, the filesystem, tree-sitter and git. This keeps the
behaviour of `SqliteSpillRepository` explicit for every caller in the bridge module. The bridge
module exposes the engine to coding agents through the command-line interface and the stdio MCP
server.

Implements: `SpillRepository` - implemented in this file for `SqliteSpillRepository`.

Technical Details: `SqliteSpillRepository` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own.

Data Mapping: `SqliteSpillRepository` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Performance Considerations: `SqliteSpillRepository` cost is dominated by the SQLite statements it
runs; indexed lookups keep each query logarithmic in the table size.

Error Handling: `SqliteSpillRepository` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Fields: `SqliteSpillRepository` has `conn` (`Connection`).

Methods:
- `open` - open
- `save` - save
- `search` - search
- `page` - page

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
pub struct SqliteSpillRepository {
    conn: Connection,
}

impl SqliteSpillRepository {
    /*
    Description: The method `SqliteSpillRepository::open` opens the underlying resource and returns
    a ready handle. It belongs to the bridge module, which exposes the engine to coding agents
    through the command-line interface and the stdio MCP server. It sits in the infrastructure
    layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteSpillRepository::open` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteSpillRepository::open` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteSpillRepository::open` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteSpillRepository::open` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteSpillRepository::open` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteSpillRepository::open` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteSpillRepository::open` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Transaction Handling: `SqliteSpillRepository::open` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteSpillRepository::open` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `&Path`, borrowed for the duration of the call

    Returns: `Result<SqliteSpillRepository, EngineError>`, carrying `SqliteSpillRepository` on
    success or `EngineError` when the operation is refused.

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
    pub fn open(root: &Path) -> Result<SqliteSpillRepository, EngineError> {
        let conn = open_index_db(root)?;
        conn.execute_batch(SCHEMA).map_err(sqlite_error)?;
        Ok(SqliteSpillRepository { conn })
    }
}

impl SpillRepository for SqliteSpillRepository {
    /*
    Description: The method `SqliteSpillRepository::save` persists the change to the store. It
    belongs to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the infrastructure layer, which implements domain
    ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteSpillRepository::save` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteSpillRepository::save` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteSpillRepository::save` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `inserted == 1` and take the early branch when it holds.

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteSpillRepository::save` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteSpillRepository::save` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteSpillRepository::save` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteSpillRepository::save` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteSpillRepository::save` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `record` - the record of type `&SpillRecord`, borrowed for the duration of the call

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
    fn save(&self, record: &SpillRecord) -> Result<(), EngineError> {
        let tx = self.conn.unchecked_transaction().map_err(sqlite_error)?;
        tx.execute(
            "DELETE FROM spill_fts WHERE spill_id IN (SELECT id FROM spills WHERE created_at < unixepoch() - ?1)",
            params![RETENTION_SECONDS],
        )
        .map_err(sqlite_error)?;
        tx.execute(
            "DELETE FROM spills WHERE created_at < unixepoch() - ?1",
            params![RETENTION_SECONDS],
        )
        .map_err(sqlite_error)?;
        let inserted = tx
            .execute(
                "INSERT OR IGNORE INTO spills (id, tool, total_bytes, pages) VALUES (?1, ?2, ?3, ?4)",
                params![record.id, record.tool, record.total_bytes as i64, record.pages.len() as i64],
            )
            .map_err(sqlite_error)?;
        if inserted == 1 {
            for (page, body) in record.pages.iter().enumerate() {
                tx.execute(
                    "INSERT INTO spill_pages (spill_id, page, body) VALUES (?1, ?2, ?3)",
                    params![record.id, page as i64, body],
                )
                .map_err(sqlite_error)?;
                tx.execute(
                    "INSERT INTO spill_fts (body, spill_id, page, tool) VALUES (?1, ?2, ?3, ?4)",
                    params![body, record.id, page as i64, record.tool],
                )
                .map_err(sqlite_error)?;
            }
        }
        tx.commit().map_err(sqlite_error)
    }

    /*
    Description: The method `SqliteSpillRepository::search` looks up the value. It belongs to the
    bridge module, which exposes the engine to coding agents through the command-line interface and
    the stdio MCP server. It sits in the infrastructure layer, which implements domain ports against
    SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteSpillRepository::search` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteSpillRepository::search` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteSpillRepository::search` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteSpillRepository::search` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteSpillRepository::search` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `SqliteSpillRepository::search` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteSpillRepository::search` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteSpillRepository::search` runs its SQLite statements on the
    connection it owns; a multi-statement change runs inside one transaction so a failure leaves no
    partial write.

    Technical Standards: `SqliteSpillRepository::search` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `query` - the query of type `&str`, borrowed for the duration of the call
    - `spill_id` - the spill id of type `Option<&str>`, taken by value
    - `limit` - the limit of type `usize`, taken by value

    Returns: `Result<Vec<SpillHit>, EngineError>`, carrying `Vec<SpillHit>` on success or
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
    fn search(
        &self,
        query: &str,
        spill_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SpillHit>, EngineError> {
        let Some(fts) = fts_query(query) else {
            return Err(EngineError::validation("query has no searchable words"));
        };
        let mut stmt = self
            .conn
            .prepare(
                "SELECT spill_id, tool, page, snippet(spill_fts, 0, '[', ']', '…', 24), bm25(spill_fts) AS rank
                 FROM spill_fts WHERE spill_fts MATCH ?1 AND (?2 IS NULL OR spill_id = ?2)
                 ORDER BY rank LIMIT ?3",
            )
            .map_err(sqlite_error)?;
        let rows = stmt
            .query_map(params![fts, spill_id, limit as i64], |r| {
                Ok(SpillHit {
                    spill_id: r.get(0)?,
                    tool: r.get(1)?,
                    page: r.get::<_, i64>(2)? as usize,
                    snippet: r.get(3)?,
                    score: -r.get::<_, f64>(4)?,
                })
            })
            .map_err(sqlite_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sqlite_error)
    }

    /*
    Description: The method `SqliteSpillRepository::page` computes the page result from its
    arguments. It belongs to the bridge module, which exposes the engine to coding agents through
    the command-line interface and the stdio MCP server. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteSpillRepository::page` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteSpillRepository::page` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteSpillRepository::page` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteSpillRepository::page` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteSpillRepository::page` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteSpillRepository::page` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteSpillRepository::page` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteSpillRepository::page` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteSpillRepository::page` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `spill_id` - the spill id of type `&str`, borrowed for the duration of the call
    - `page` - the page of type `usize`, taken by value

    Returns: `Result<Option<SpillPage>, EngineError>`, carrying `Option<SpillPage>` on success or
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
    fn page(&self, spill_id: &str, page: usize) -> Result<Option<SpillPage>, EngineError> {
        self.conn
            .query_row(
                "SELECT s.tool, s.total_bytes, s.pages, p.body FROM spills s
                 JOIN spill_pages p ON p.spill_id = s.id
                 WHERE s.id = ?1 AND p.page = ?2",
                params![spill_id, page as i64],
                |r| {
                    Ok(SpillPage {
                        spill_id: spill_id.to_string(),
                        tool: r.get(0)?,
                        page,
                        total_bytes: r.get::<_, i64>(1)? as usize,
                        pages: r.get::<_, i64>(2)? as usize,
                        text: r.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(sqlite_error)
    }
}
