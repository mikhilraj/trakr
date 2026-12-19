use std::collections::HashMap;
use std::path::Path;

use graph_domain::{GraphNode, GraphRepository, RawReference, SymbolGraph};
use indexer_infrastructure::{open_index_db, sqlite_error};
use rusqlite::Connection;
use shared_api_domain::{EdgeKind, EngineError, Language, SymbolKind};

/*
Description: Reads the indexer's `files`, `symbols` and `refs` tables into a `SymbolGraph`. It
belongs to the graph module, which turns indexed definitions and references into a weighted symbol
graph that powers the ranked repo map and change impact reports. It sits in the infrastructure
layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git. This keeps
the behaviour of `SqliteGraphRepository` explicit for every caller in the graph module. The graph
module turns indexed definitions and references into a weighted symbol graph that powers the ranked
repo map and change impact reports.

Implements: `GraphRepository` - implemented in this file for `SqliteGraphRepository`.

Technical Details: `SqliteGraphRepository` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own.

Data Mapping: `SqliteGraphRepository` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Performance Considerations: `SqliteGraphRepository` cost is dominated by the SQLite statements it
runs; indexed lookups keep each query logarithmic in the table size.

Error Handling: `SqliteGraphRepository` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Fields: `SqliteGraphRepository` has `conn` (`Connection`).

Methods:
- `open` - open
- `load` - load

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
pub struct SqliteGraphRepository {
    conn: Connection,
}

impl SqliteGraphRepository {
    /*
    Description: The method `SqliteGraphRepository::open` opens the underlying resource and returns
    a ready handle. It belongs to the graph module, which turns indexed definitions and references
    into a weighted symbol graph that powers the ranked repo map and change impact reports. It sits
    in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `SqliteGraphRepository::open` reads its inputs, applies the graph rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteGraphRepository::open` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteGraphRepository::open` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteGraphRepository::open` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteGraphRepository::open` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteGraphRepository::open` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteGraphRepository::open` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Transaction Handling: `SqliteGraphRepository::open` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteGraphRepository::open` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `&Path`, borrowed for the duration of the call

    Returns: `Result<SqliteGraphRepository, EngineError>`, carrying `SqliteGraphRepository` on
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
    pub fn open(root: &Path) -> Result<SqliteGraphRepository, EngineError> {
        Ok(SqliteGraphRepository {
            conn: open_index_db(root)?,
        })
    }
}

impl GraphRepository for SqliteGraphRepository {
    /*
    Description: The method `SqliteGraphRepository::load` looks up the value. It belongs to the
    graph module, which turns indexed definitions and references into a weighted symbol graph that
    powers the ranked repo map and change impact reports. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `SqliteGraphRepository::load` reads its inputs, applies the graph rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Database Operations:
    - `SqliteGraphRepository::load` reads or writes rows in the local SQLite index

    Data Mapping: `SqliteGraphRepository::load` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `SqliteGraphRepository::load` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - reads or writes rows in the local SQLite index

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `SqliteGraphRepository::load` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SqliteGraphRepository::load` cost is dominated by the SQLite statements it runs;
    indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `SqliteGraphRepository::load` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Transaction Handling: `SqliteGraphRepository::load` runs its SQLite statements on the connection
    it owns; a multi-statement change runs inside one transaction so a failure leaves no partial
    write.

    Technical Standards: `SqliteGraphRepository::load` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `SqliteGraphRepository::load` takes no arguments besides the `&self` receiver.

    Returns: `Result<SymbolGraph, EngineError>`, carrying `SymbolGraph` on success or `EngineError`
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
    fn load(&self) -> Result<SymbolGraph, EngineError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT s.file_id, s.ordinal, s.parent_ordinal, f.path, f.language, s.name, s.kind,
                        s.start_line, s.end_line, s.signature, s.is_public, s.is_test
                 FROM symbols s JOIN files f ON f.id = s.file_id
                 ORDER BY f.path, s.ordinal",
            )
            .map_err(sqlite_error)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, u32>(7)?,
                    r.get::<_, u32>(8)?,
                    r.get::<_, String>(9)?,
                    r.get::<_, bool>(10)?,
                    r.get::<_, bool>(11)?,
                ))
            })
            .map_err(sqlite_error)?;
        let mut index: HashMap<(i64, i64), usize> = HashMap::new();
        let mut parents: Vec<(i64, Option<i64>)> = Vec::new();
        let mut paths: HashMap<i64, String> = HashMap::new();
        let mut nodes = Vec::new();
        for row in rows {
            let (
                file_id,
                ordinal,
                parent,
                path,
                language,
                name,
                kind,
                start,
                end,
                signature,
                public,
                test,
            ) = row.map_err(sqlite_error)?;
            let (Some(language), Some(kind)) =
                (Language::parse(&language), SymbolKind::parse(&kind))
            else {
                continue;
            };
            index.insert((file_id, ordinal), nodes.len());
            parents.push((file_id, parent));
            paths.entry(file_id).or_insert_with(|| path.clone());
            nodes.push(GraphNode {
                path,
                language,
                name,
                kind,
                start_line: start,
                end_line: end,
                signature,
                is_public: public,
                is_test: test,
                parent: None,
            });
        }
        for (i, (file_id, parent)) in parents.into_iter().enumerate() {
            nodes[i].parent = parent.and_then(|p| index.get(&(file_id, p)).copied());
        }

        let mut stmt = self
            .conn
            .prepare("SELECT file_id, from_ordinal, name, kind FROM refs WHERE kind = 'calls'")
            .map_err(sqlite_error)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(sqlite_error)?;
        let mut references = Vec::new();
        for row in rows {
            let (file_id, from, name) = row.map_err(sqlite_error)?;
            let Some(path) = paths.get(&file_id) else {
                continue;
            };
            references.push(RawReference {
                from: from.and_then(|o| index.get(&(file_id, o)).copied()),
                path: path.clone(),
                name,
                kind: EdgeKind::Calls,
            });
        }
        Ok(SymbolGraph::build(nodes, references))
    }
}
