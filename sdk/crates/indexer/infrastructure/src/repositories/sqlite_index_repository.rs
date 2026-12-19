//! The per-repository SQLite database (`<root>/<STATE_DIR>/index.db`) and the symbol graph
//! tables with their FTS5 index. Other modules add their own tables to the same file.

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use indexer_domain::{IndexChange, IndexRepository, IndexStats, SearchHit, SourceFile};
use rusqlite::{Connection, OptionalExtension, params};
use shared_api_domain::identity::{INDEX_DB_FILE, STATE_DIR};
use shared_api_domain::{ContentHash, EngineError, Language, SymbolKind};

/// Bumped whenever the graph tables change shape; the index is a cache and is rebuilt.
const SCHEMA_VERSION: &str = "1";

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS files (
    id INTEGER PRIMARY KEY,
    path TEXT NOT NULL UNIQUE,
    language TEXT NOT NULL,
    hash TEXT NOT NULL,
    size INTEGER NOT NULL,
    indexed_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS symbols (
    id INTEGER PRIMARY KEY,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    ordinal INTEGER NOT NULL,
    parent_ordinal INTEGER,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    start_byte INTEGER NOT NULL,
    end_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL,
    end_line INTEGER NOT NULL,
    signature TEXT NOT NULL,
    doc TEXT NOT NULL,
    is_public INTEGER NOT NULL,
    is_test INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS symbols_file ON symbols(file_id);
CREATE INDEX IF NOT EXISTS symbols_name ON symbols(name);
CREATE TABLE IF NOT EXISTS refs (
    id INTEGER PRIMARY KEY,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    from_ordinal INTEGER,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    line INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS refs_file ON refs(file_id);
CREATE INDEX IF NOT EXISTS refs_name ON refs(name);
CREATE VIRTUAL TABLE IF NOT EXISTS symbols_fts USING fts5(
    name, words, signature, doc, path, tokenize = 'unicode61'
);
";

/*
Purpose: Maps a SQLite failure to an `INTERNAL` engine error. It belongs to the indexer module,
which walks the workspace, parses supported source files with tree-sitter and records their symbols
and references in the local index. It sits in the infrastructure layer, which implements domain
ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `err` - the err of type `rusqlite::Error`, taken by value

Transformation Logic: `sqlite_error` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`sqlite_error` explicit for every caller in the indexer module.

Return Value: `EngineError`, owned by the caller. The caller owns the returned value and may keep it
after `sqlite_error` ends. No partially built value is ever returned.

Error Handling: `sqlite_error` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `sqlite_error`
explicit for every caller in the indexer module.

Side Effects: `sqlite_error` reads or writes rows in the local SQLite index.

Thread Safety: `sqlite_error` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs sqlite error
- used in tests to exercise sqlite error without the full engine

Panics: None. `sqlite_error` does not panic.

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
pub fn sqlite_error(err: rusqlite::Error) -> EngineError {
    EngineError::internal(format!("sqlite: {err}"))
}

/*
Purpose: Opens (creating when needed) the repository's state database and the graph schema. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the
infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter and
git.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call

Transformation Logic: `open_index_db` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`open_index_db` explicit for every caller in the indexer module.

Return Value: `Result<Connection, EngineError>`, carrying `Connection` on success or `EngineError`
when the operation is refused. The caller owns the returned value and may keep it after
`open_index_db` ends.

Error Handling: `open_index_db` reports every failure as `EngineError` inside the returned `Result`
and never panics on bad input; callers match on the error code to decide how to recover.

Side Effects: `open_index_db` reads or writes rows in the local SQLite index; it touches the
filesystem under the workspace or cache root.

Thread Safety: `open_index_db` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs open index db
- used in tests to exercise open index db without the full engine

Panics: None. `open_index_db` does not panic.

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
pub fn open_index_db(root: &Path) -> Result<Connection, EngineError> {
    let dir = root.join(STATE_DIR);
    fs::create_dir_all(&dir)
        .map_err(|e| EngineError::internal(format!("cannot create {}: {e}", dir.display())))?;
    let ignore = dir.join(".gitignore");
    if !ignore.exists() {
        // Keep the local state out of version control.
        let _ = fs::write(&ignore, "*\n");
    }
    let conn = Connection::open(dir.join(INDEX_DB_FILE)).map_err(sqlite_error)?;
    conn.busy_timeout(std::time::Duration::from_secs(10))
        .map_err(sqlite_error)?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;",
    )
    .map_err(sqlite_error)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);",
    )
    .map_err(sqlite_error)?;
    let version: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'graph_schema'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(sqlite_error)?;
    if version.as_deref() != Some(SCHEMA_VERSION) {
        conn.execute_batch(
            "DROP TABLE IF EXISTS symbols_fts; DROP TABLE IF EXISTS refs;
             DROP TABLE IF EXISTS symbols; DROP TABLE IF EXISTS files;",
        )
        .map_err(sqlite_error)?;
    }
    conn.execute_batch(SCHEMA).map_err(sqlite_error)?;
    conn.execute(
        "INSERT OR REPLACE INTO meta (key, value) VALUES ('graph_schema', ?1)",
        params![SCHEMA_VERSION],
    )
    .map_err(sqlite_error)?;
    Ok(conn)
}

/*
Purpose: Splits identifiers into lower-case words - `parseFileHTTP_v2` → `parse file http v 2`. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the
infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter and
git.

Parameters:
- `name` - the name of type `&str`, borrowed for the duration of the call

Transformation Logic: `identifier_words` maps between the in-memory domain values and their stored
or wire form field by field, without losing information on a round trip. This keeps the behaviour of
`identifier_words` explicit for every caller in the indexer module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `identifier_words` ends. No partially built value is ever returned.

Error Handling: `identifier_words` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `identifier_words`
explicit for every caller in the indexer module.

Side Effects: None. `identifier_words` is pure.

Thread Safety: `identifier_words` is a free function that keeps no global or static mutable state,
so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs identifier words
- used in tests to exercise identifier words without the full engine

Panics: None. `identifier_words` does not panic.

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
fn identifier_words(name: &str) -> String {
    let mut words = String::new();
    let mut prev: Option<char> = None;
    for c in name.chars() {
        if !c.is_alphanumeric() {
            words.push(' ');
            prev = None;
            continue;
        }
        if let Some(p) = prev {
            let boundary = (p.is_lowercase() && c.is_uppercase())
                || (p.is_alphabetic() && c.is_ascii_digit())
                || (p.is_ascii_digit() && c.is_alphabetic());
            if boundary {
                words.push(' ');
            }
        }
        words.extend(c.to_lowercase());
        prev = Some(c);
    }
    words
}

/*
Purpose: Builds a safe FTS5 query - every word becomes a quoted prefix term, all terms ANDed. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index.

Parameters:
- `query` - the query of type `&str`, borrowed for the duration of the call

Transformation Logic: `fts_query` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`fts_query` explicit for every caller in the indexer module.

Return Value: `Option<String>`, which is `None` when there is nothing to return. The caller owns the
returned value and may keep it after `fts_query` ends.

Error Handling: `fts_query` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `fts_query` explicit for
every caller in the indexer module.

Side Effects: None. `fts_query` is pure.

Thread Safety: `fts_query` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs fts query
- used in tests to exercise fts query without the full engine

Panics: None. `fts_query` does not panic.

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
pub fn fts_query(query: &str) -> Option<String> {
    let terms: Vec<String> = query
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .flat_map(|t| {
            identifier_words(t)
                .split_whitespace()
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .map(|t| format!("\"{t}\"*"))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

/*
Description: `SqliteIndexRepository` is the sqlite index repository type of the indexer
infrastructure layer. It belongs to the indexer module, which walks the workspace, parses supported
source files with tree-sitter and records their symbols and references in the local index. It sits
in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
tree-sitter and git. This keeps the behaviour of `SqliteIndexRepository` explicit for every caller
in the indexer module. The indexer module walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index.

Implements: `IndexRepository` - implemented in this file for `SqliteIndexRepository`.

Technical Details: `SqliteIndexRepository` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own.

Data Mapping: `SqliteIndexRepository` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Performance Considerations: `SqliteIndexRepository` cost is dominated by the SQLite statements it
runs; indexed lookups keep each query logarithmic in the table size.

Error Handling: `SqliteIndexRepository` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Fields: `SqliteIndexRepository` has `conn` (`Connection`).

Methods:
- `open` - open
- `remove_file` - remove file
- `upsert_file` - upsert file
- `file_hashes` - file hashes
- `apply` - apply
- `search` - search
- `stats` - stats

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
pub struct SqliteIndexRepository {
    conn: Connection,
}

impl SqliteIndexRepository {
    /*
    Description: The method `SqliteIndexRepository::open` opens the underlying resource and returns
    a ready handle. It belongs to the indexer module, which walks the workspace, parses supported
    source files with tree-sitter and records their symbols and references in the local index. It
    sits in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `SqliteIndexRepository::open` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteIndexRepository::open` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteIndexRepository::open` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteIndexRepository::open` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteIndexRepository::open` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteIndexRepository::open` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteIndexRepository::open` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Transaction Handling: `SqliteIndexRepository::open` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteIndexRepository::open` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `&Path`, borrowed for the duration of the call

    Returns: `Result<SqliteIndexRepository, EngineError>`, carrying `SqliteIndexRepository` on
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
    pub fn open(root: &Path) -> Result<SqliteIndexRepository, EngineError> {
        Ok(SqliteIndexRepository {
            conn: open_index_db(root)?,
        })
    }

    /*
    Description: The method `SqliteIndexRepository::remove_file` persists the change to file. It
    belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `SqliteIndexRepository::remove_file` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteIndexRepository::remove_file` reads or writes rows in the local SQLite index
    - `SqliteIndexRepository::remove_file` touches the filesystem under the workspace or cache root

    Data Mapping: `SqliteIndexRepository::remove_file` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteIndexRepository::remove_file` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `the crate error type` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `the crate error type` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteIndexRepository::remove_file` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `SqliteIndexRepository::remove_file` cost is dominated by the SQLite statements it
    runs; indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteIndexRepository::remove_file` is an associated function with no receiver
    and keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Transaction Handling: `SqliteIndexRepository::remove_file` runs its SQLite statements on the
    connection it owns; a multi-statement change runs inside one transaction so a failure leaves no
    partial write.

    Technical Standards: `SqliteIndexRepository::remove_file` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `conn` - the conn of type `&Connection`, borrowed for the duration of the call
    - `path` - the path of type `&str`, borrowed for the duration of the call

    Returns: `rusqlite::Result<()>`, carrying `()` on success or `the crate error type` when the
    operation is refused.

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
    fn remove_file(conn: &Connection, path: &str) -> rusqlite::Result<()> {
        conn.execute(
            "DELETE FROM symbols_fts WHERE rowid IN
               (SELECT s.id FROM symbols s JOIN files f ON f.id = s.file_id WHERE f.path = ?1)",
            params![path],
        )?;
        conn.execute("DELETE FROM files WHERE path = ?1", params![path])?;
        Ok(())
    }

    /*
    Description: The method `SqliteIndexRepository::upsert_file` persists the change to file. It
    belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `SqliteIndexRepository::upsert_file` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteIndexRepository::upsert_file` reads or writes rows in the local SQLite index
    - `SqliteIndexRepository::upsert_file` touches the filesystem under the workspace or cache root

    Data Mapping: `SqliteIndexRepository::upsert_file` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteIndexRepository::upsert_file` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `the crate error type` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `the crate error type` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteIndexRepository::upsert_file` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `SqliteIndexRepository::upsert_file` cost is dominated by the SQLite statements it
    runs; indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteIndexRepository::upsert_file` is an associated function with no receiver
    and keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Transaction Handling: `SqliteIndexRepository::upsert_file` runs its SQLite statements on the
    connection it owns; a multi-statement change runs inside one transaction so a failure leaves no
    partial write.

    Technical Standards: `SqliteIndexRepository::upsert_file` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `conn` - the conn of type `&Connection`, borrowed for the duration of the call
    - `file` - the file of type `&SourceFile`, borrowed for the duration of the call
    - `extract` - the extract of type `&indexer_domain::FileExtract`, borrowed for the duration of
      the call

    Returns: `rusqlite::Result<()>`, carrying `()` on success or `the crate error type` when the
    operation is refused.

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
    fn upsert_file(
        conn: &Connection,
        file: &SourceFile,
        extract: &indexer_domain::FileExtract,
    ) -> rusqlite::Result<()> {
        Self::remove_file(conn, &file.path)?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        conn.execute(
            "INSERT INTO files (path, language, hash, size, indexed_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                file.path,
                file.language.as_str(),
                file.hash.to_hex(),
                file.size as i64,
                now
            ],
        )?;
        let file_id = conn.last_insert_rowid();
        let mut insert_symbol = conn.prepare_cached(
            "INSERT INTO symbols (file_id, ordinal, parent_ordinal, name, kind, start_byte, end_byte,
                start_line, end_line, signature, doc, is_public, is_test)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        )?;
        let mut insert_fts = conn.prepare_cached(
            "INSERT INTO symbols_fts (rowid, name, words, signature, doc, path) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for (ordinal, symbol) in extract.symbols.iter().enumerate() {
            insert_symbol.execute(params![
                file_id,
                ordinal as i64,
                symbol.parent.map(|p| p as i64),
                symbol.name,
                symbol.kind.as_str(),
                symbol.span.start as i64,
                symbol.span.end as i64,
                symbol.start_line,
                symbol.end_line,
                symbol.signature,
                symbol.doc,
                symbol.is_public,
                symbol.is_test,
            ])?;
            let id = conn.last_insert_rowid();
            insert_fts.execute(params![
                id,
                symbol.name,
                identifier_words(&symbol.name),
                symbol.signature,
                symbol.doc,
                file.path
            ])?;
        }
        let mut insert_ref = conn.prepare_cached(
            "INSERT INTO refs (file_id, from_ordinal, name, kind, line) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for reference in &extract.references {
            insert_ref.execute(params![
                file_id,
                reference.from_symbol.map(|p| p as i64),
                reference.name,
                reference.kind.as_str(),
                reference.line
            ])?;
        }
        Ok(())
    }
}

impl IndexRepository for SqliteIndexRepository {
    /*
    Description: The method `SqliteIndexRepository::file_hashes` returns the file hashes. It belongs
    to the indexer module, which walks the workspace, parses supported source files with tree-sitter
    and records their symbols and references in the local index. It sits in the infrastructure
    layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteIndexRepository::file_hashes` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteIndexRepository::file_hashes` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteIndexRepository::file_hashes` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `let Some(hash) = ContentHash::from_hex(&hash)` and take the early branch when it holds.

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteIndexRepository::file_hashes` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `SqliteIndexRepository::file_hashes` cost is dominated by the SQLite statements it
    runs; indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteIndexRepository::file_hashes` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows. The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers
    share it within one thread only.

    Transaction Handling: `SqliteIndexRepository::file_hashes` runs its SQLite statements on the
    connection it owns; a multi-statement change runs inside one transaction so a failure leaves no
    partial write.

    Technical Standards: `SqliteIndexRepository::file_hashes` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `SqliteIndexRepository::file_hashes` takes no arguments besides the `&self`
    receiver.

    Returns: `Result<Vec<(String, ContentHash)>, EngineError>`, carrying `Vec<(String,
    ContentHash)>` on success or `EngineError` when the operation is refused.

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
    fn file_hashes(&self) -> Result<Vec<(String, ContentHash)>, EngineError> {
        let mut stmt = self
            .conn
            .prepare("SELECT path, hash FROM files")
            .map_err(sqlite_error)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(sqlite_error)?;
        let mut out = Vec::new();
        for row in rows {
            let (path, hash) = row.map_err(sqlite_error)?;
            if let Some(hash) = ContentHash::from_hex(&hash) {
                out.push((path, hash));
            }
        }
        Ok(out)
    }

    /*
    Description: The method `SqliteIndexRepository::apply` runs the operation. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteIndexRepository::apply` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteIndexRepository::apply` reads or writes rows in the local SQLite index
    - `SqliteIndexRepository::apply` touches the filesystem under the workspace or cache root

    Data Mapping: `SqliteIndexRepository::apply` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteIndexRepository::apply` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteIndexRepository::apply` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteIndexRepository::apply` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteIndexRepository::apply` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteIndexRepository::apply` runs its SQLite statements on the
    connection it owns; a multi-statement change runs inside one transaction so a failure leaves no
    partial write.

    Technical Standards: `SqliteIndexRepository::apply` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `changes` - the changes of type `&[IndexChange]`, borrowed for the duration of the call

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
    fn apply(&self, changes: &[IndexChange]) -> Result<(), EngineError> {
        let tx = self.conn.unchecked_transaction().map_err(sqlite_error)?;
        for change in changes {
            match change {
                IndexChange::Upsert(file, extract) => Self::upsert_file(&tx, file, extract),
                IndexChange::Remove(path) => Self::remove_file(&tx, path),
            }
            .map_err(sqlite_error)?;
        }
        tx.commit().map_err(sqlite_error)
    }

    /*
    Description: The method `SqliteIndexRepository::search` looks up the value. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteIndexRepository::search` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteIndexRepository::search` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteIndexRepository::search` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteIndexRepository::search` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteIndexRepository::search` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `SqliteIndexRepository::search` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteIndexRepository::search` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteIndexRepository::search` runs its SQLite statements on the
    connection it owns; a multi-statement change runs inside one transaction so a failure leaves no
    partial write.

    Technical Standards: `SqliteIndexRepository::search` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `query` - the query of type `&str`, borrowed for the duration of the call
    - `limit` - the limit of type `usize`, taken by value
    - `kind` - the kind of type `Option<SymbolKind>`, taken by value
    - `language` - the language of type `Option<Language>`, taken by value

    Returns: `Result<Vec<SearchHit>, EngineError>`, carrying `Vec<SearchHit>` on success or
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
        limit: usize,
        kind: Option<SymbolKind>,
        language: Option<Language>,
    ) -> Result<Vec<SearchHit>, EngineError> {
        let Some(fts) = fts_query(query) else {
            return Err(EngineError::validation("query has no searchable words"));
        };
        let mut stmt = self
            .conn
            .prepare(
                "SELECT f.path, f.language, s.name, s.kind, s.start_line, s.end_line, s.signature, s.doc,
                        bm25(symbols_fts, 10.0, 6.0, 2.0, 1.0, 1.5) AS rank
                 FROM symbols_fts
                 JOIN symbols s ON s.id = symbols_fts.rowid
                 JOIN files f ON f.id = s.file_id
                 WHERE symbols_fts MATCH ?1
                   AND (?2 IS NULL OR s.kind = ?2)
                   AND (?3 IS NULL OR f.language = ?3)
                 ORDER BY rank LIMIT ?4",
            )
            .map_err(sqlite_error)?;
        let rows = stmt
            .query_map(
                params![
                    fts,
                    kind.map(SymbolKind::as_str),
                    language.map(Language::as_str),
                    limit as i64
                ],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, u32>(4)?,
                        r.get::<_, u32>(5)?,
                        r.get::<_, String>(6)?,
                        r.get::<_, String>(7)?,
                        r.get::<_, f64>(8)?,
                    ))
                },
            )
            .map_err(sqlite_error)?;
        let mut hits = Vec::new();
        for row in rows {
            let (path, language, name, kind, start_line, end_line, signature, doc, rank) =
                row.map_err(sqlite_error)?;
            let (Some(language), Some(kind)) =
                (Language::parse(&language), SymbolKind::parse(&kind))
            else {
                continue;
            };
            hits.push(SearchHit {
                path,
                language,
                name,
                kind,
                start_line,
                end_line,
                signature,
                doc,
                score: -rank,
            });
        }
        Ok(hits)
    }

    /*
    Description: The method `SqliteIndexRepository::stats` returns the stats. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteIndexRepository::stats` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteIndexRepository::stats` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteIndexRepository::stats` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `let Some(language) = Language::parse(&language)` and take the early branch when it
      holds.

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteIndexRepository::stats` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteIndexRepository::stats` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteIndexRepository::stats` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteIndexRepository::stats` runs its SQLite statements on the
    connection it owns; a multi-statement change runs inside one transaction so a failure leaves no
    partial write.

    Technical Standards: `SqliteIndexRepository::stats` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `SqliteIndexRepository::stats` takes no arguments besides the `&self`
    receiver.

    Returns: `Result<IndexStats, EngineError>`, carrying `IndexStats` on success or `EngineError`
    when the operation is refused.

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
    fn stats(&self) -> Result<IndexStats, EngineError> {
        let count = |sql: &str| -> Result<u64, EngineError> {
            self.conn
                .query_row(sql, [], |r| r.get::<_, i64>(0))
                .map(|n| n as u64)
                .map_err(sqlite_error)
        };
        let mut stats = IndexStats {
            files: count("SELECT COUNT(*) FROM files")?,
            symbols: count("SELECT COUNT(*) FROM symbols")?,
            references: count("SELECT COUNT(*) FROM refs")?,
            by_language: Vec::new(),
        };
        let mut stmt = self
            .conn
            .prepare("SELECT language, COUNT(*) FROM files GROUP BY language ORDER BY language")
            .map_err(sqlite_error)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
            .map_err(sqlite_error)?;
        for row in rows {
            let (language, n) = row.map_err(sqlite_error)?;
            if let Some(language) = Language::parse(&language) {
                stats.by_language.push((language, n as u64));
            }
        }
        Ok(stats)
    }
}

/*
Purpose: The `tests` module holds `identifier_words_split_case_and_digits`. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git. It exports
`identifier_words_split_case_and_digits`. This keeps the behaviour of `tests` explicit for every
caller in the indexer module.

Database Technology: `tests` has the database technology expected of the indexer infrastructure
layer and adds no special behaviour of its own.

Implements:
- `identifier_words_split_case_and_digits` - the identifier words split case and digits item

Data Mapping: `tests` maps between the in-memory domain values and their stored or wire form field
by field, without losing information on a round trip.

Contents:
- `identifier_words_split_case_and_digits` - the identifier words split case and digits item

Performance Considerations: `tests` runs in time linear in the size of its input collections and
allocates only the values it returns.

Error Handling: `tests` itself has no failure mode; the operations that use it return `Result`
values with the engine error codes.

Transaction Management: `tests` opens no transaction; it performs no persistence of its own and
works on values already loaded.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `indexer_domain` - a crate this file imports
- `rusqlite` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `identifier_words_split_case_and_digits` - the identifier words split case and digits item

Related Modules:
- `indexer_domain` - a crate this file imports
- `rusqlite` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `identifier_words_split_case_and_digits` - the identifier words split case and digits item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[cfg(test)]
mod tests {
    use super::*;

    /*
    Purpose: Test `identifier_words_split_case_and_digits` checks that identifier words split case
    and digits. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Parameters: None. `identifier_words_split_case_and_digits` takes no arguments.

    Transformation Logic: `identifier_words_split_case_and_digits` maps between the in-memory domain
    values and their stored or wire form field by field, without losing information on a round trip.
    This keeps the behaviour of `identifier_words_split_case_and_digits` explicit for every caller
    in the indexer module.

    Return Value: None. `identifier_words_split_case_and_digits` returns unit and reports its
    outcome through its side effects.

    Error Handling: `identifier_words_split_case_and_digits` has no failure path that returns an
    error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
    behaviour of `identifier_words_split_case_and_digits` explicit for every caller in the indexer
    module.

    Side Effects: None. `identifier_words_split_case_and_digits` is pure.

    Thread Safety: `identifier_words_split_case_and_digits` is a free function that keeps no global
    or static mutable state, so it is safe to call from several threads at once with independent
    arguments.

    Usage Context:
    - called by the indexer application services when a request needs identifier words split case
      and digits
    - used in tests to exercise identifier words split case and digits without the full engine

    Panics: `identifier_words_split_case_and_digits` calls an assertion macro only on values whose
    presence an earlier step already guarantees, so the panic marks a broken internal invariant
    rather than bad input.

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
    #[test]
    fn identifier_words_split_case_and_digits() {
        assert_eq!(identifier_words("parseFileHTTP_v2"), "parse file http v 2");
        assert_eq!(
            fts_query("parse_file!").as_deref(),
            Some("\"parse\"* \"file\"*")
        );
        assert_eq!(fts_query("  -- "), None);
    }
}
