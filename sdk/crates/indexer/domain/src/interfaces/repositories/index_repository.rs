use shared_api_domain::{ContentHash, EngineError, Language, SymbolKind};

use crate::models::entities::source_file::SourceFile;
use crate::models::value_objects::file_extract::FileExtract;
use crate::models::value_objects::index_stats::IndexStats;
use crate::models::value_objects::search_hit::SearchHit;

/*
Purpose: One change applied to the index. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the domain layer, which holds pure types and rules and performs no
I/O. This keeps the behaviour of `IndexChange` explicit for every caller in the indexer module. The
indexer module walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index.

Error Categories:
- `IndexChange` returns no status code; it cannot fail
- `IndexChange` applies the same rule on every call, independent of call order

Business Implications:
- `IndexChange` keeps the indexer module rules in one place so every caller applies them the same
  way
- `IndexChange` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Recovery Guidance:
- `IndexChange` returns no status code; it cannot fail
- `IndexChange` applies the same rule on every call, independent of call order

Usage Context:
- called by the indexer application services when a request needs index change
- used in tests to exercise index change without the full engine

Variants:
- `Upsert` - the upsert case
- `Remove` - the remove case
- `IndexChange` applies the same rule on every call, independent of call order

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
#[derive(Debug, Clone)]
pub enum IndexChange {
    Upsert(SourceFile, FileExtract),
    Remove(String),
}

/*
Description: The persisted symbol graph with full-text search. It belongs to the indexer module,
which walks the workspace, parses supported source files with tree-sitter and records their symbols
and references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O. This keeps the behaviour of `IndexRepository` explicit for every caller in the
indexer module.

Persistence Rules: `IndexRepository` runs its SQLite statements on the connection it owns; a
multi-statement change runs inside one transaction so a failure leaves no partial write. This keeps
the behaviour of `IndexRepository` explicit for every caller in the indexer module. The indexer
module walks the workspace, parses supported source files with tree-sitter and records their symbols
and references in the local index.

Contract Guarantees:
- `IndexRepository` never returns a value that breaks the invariants of its own type
- `IndexRepository` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `IndexRepository` keeps the indexer module rules in one place so every caller applies them the
  same way
- `IndexRepository` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Usage Context:
- called by the indexer application services when a request needs index repository
- used in tests to exercise index repository without the full engine

Methods:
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
pub trait IndexRepository {
    /*
    Description: Path and content hash of every indexed file. It belongs to the indexer module,
    which walks the workspace, parses supported source files with tree-sitter and records their
    symbols and references in the local index. It sits in the domain layer, which holds pure types
    and rules and performs no I/O.

    Algorithm: `IndexRepository::file_hashes` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Persistence Rules: `IndexRepository::file_hashes` opens no transaction; it performs no
    persistence of its own and works on values already loaded. This keeps the behaviour of
    `IndexRepository::file_hashes` explicit for every caller in the indexer module. The indexer
    module walks the workspace, parses supported source files with tree-sitter and records their
    symbols and references in the local index.

    Validation Steps:
    1. Accept the already typed inputs of `IndexRepository::file_hashes` as valid by construction.
    2. `IndexRepository::file_hashes` applies the same rule on every call, independent of call order

    Side Effects: None. `IndexRepository::file_hashes` is pure.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `IndexRepository::file_hashes` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `IndexRepository::file_hashes` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Post-conditions: Before the call the inputs of `IndexRepository::file_hashes` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `IndexRepository::file_hashes` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `IndexRepository::file_hashes` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `IndexRepository::file_hashes` opens no transaction; it performs no
    persistence of its own and works on values already loaded. This keeps the behaviour of
    `IndexRepository::file_hashes` explicit for every caller in the indexer module.

    Persistence Standards: `IndexRepository::file_hashes` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Parameters: None. `IndexRepository::file_hashes` takes no arguments besides the `&self`
    receiver.

    Returns: `Result<Vec<(String, ContentHash)>, EngineError>`, carrying `Vec<(String,
    ContentHash)>` on success or `EngineError` when the operation is refused. The caller owns the
    returned value and may keep it after `IndexRepository::file_hashes` ends.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn file_hashes(&self) -> Result<Vec<(String, ContentHash)>, EngineError>;

    /*
    Description: Applies a batch of changes atomically. It belongs to the indexer module, which
    walks the workspace, parses supported source files with tree-sitter and records their symbols
    and references in the local index. It sits in the domain layer, which holds pure types and rules
    and performs no I/O.

    Algorithm: `IndexRepository::apply` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Persistence Rules: `IndexRepository::apply` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `IndexRepository::apply`
    explicit for every caller in the indexer module. The indexer module walks the workspace, parses
    supported source files with tree-sitter and records their symbols and references in the local
    index.

    Validation Steps:
    1. Accept the already typed inputs of `IndexRepository::apply` as valid by construction.
    2. `IndexRepository::apply` applies the same rule on every call, independent of call order

    Side Effects: None. `IndexRepository::apply` is pure.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `IndexRepository::apply` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `IndexRepository::apply` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `IndexRepository::apply` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `IndexRepository::apply` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `IndexRepository::apply` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `IndexRepository::apply` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `IndexRepository::apply`
    explicit for every caller in the indexer module.

    Persistence Standards: `IndexRepository::apply` opens no transaction; it performs no persistence
    of its own and works on values already loaded.

    Parameters:
    - `changes` - the changes of type `&[IndexChange]`, borrowed for the duration of the call;
      `IndexRepository::apply` reads it without keeping a copy after the call returns

    Returns: `Result<(), EngineError>`, carrying `()` on success or `EngineError` when the operation
    is refused. The caller owns the returned value and may keep it after `IndexRepository::apply`
    ends.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn apply(&self, changes: &[IndexChange]) -> Result<(), EngineError>;

    /*
    Description: The method `IndexRepository::search` looks up the value. It belongs to the indexer
    module, which walks the workspace, parses supported source files with tree-sitter and records
    their symbols and references in the local index. It sits in the domain layer, which holds pure
    types and rules and performs no I/O.

    Algorithm: `IndexRepository::search` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Persistence Rules: `IndexRepository::search` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of
    `IndexRepository::search` explicit for every caller in the indexer module. The indexer module
    walks the workspace, parses supported source files with tree-sitter and records their symbols
    and references in the local index.

    Validation Steps:
    1. Accept the already typed inputs of `IndexRepository::search` as valid by construction.
    2. `IndexRepository::search` applies the same rule on every call, independent of call order

    Side Effects: None. `IndexRepository::search` is pure.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `IndexRepository::search` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `IndexRepository::search` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `IndexRepository::search` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `IndexRepository::search` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `IndexRepository::search` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `IndexRepository::search` opens no transaction; it performs no persistence
    of its own and works on values already loaded. This keeps the behaviour of
    `IndexRepository::search` explicit for every caller in the indexer module.

    Persistence Standards: `IndexRepository::search` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Parameters:
    - `query` - the query of type `&str`, borrowed for the duration of the call
    - `limit` - the limit of type `usize`, taken by value
    - `kind` - the kind of type `Option<SymbolKind>`, taken by value
    - `language` - the language of type `Option<Language>`, taken by value

    Returns: `Result<Vec<SearchHit>, EngineError>`, carrying `Vec<SearchHit>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `IndexRepository::search` ends.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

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
    ) -> Result<Vec<SearchHit>, EngineError>;

    /*
    Description: The method `IndexRepository::stats` returns the stats. It belongs to the indexer
    module, which walks the workspace, parses supported source files with tree-sitter and records
    their symbols and references in the local index. It sits in the domain layer, which holds pure
    types and rules and performs no I/O.

    Algorithm: `IndexRepository::stats` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Persistence Rules: `IndexRepository::stats` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `IndexRepository::stats`
    explicit for every caller in the indexer module. The indexer module walks the workspace, parses
    supported source files with tree-sitter and records their symbols and references in the local
    index.

    Validation Steps:
    1. Accept the already typed inputs of `IndexRepository::stats` as valid by construction.
    2. `IndexRepository::stats` applies the same rule on every call, independent of call order

    Side Effects: None. `IndexRepository::stats` is pure.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `IndexRepository::stats` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `IndexRepository::stats` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `IndexRepository::stats` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `IndexRepository::stats` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `IndexRepository::stats` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `IndexRepository::stats` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `IndexRepository::stats`
    explicit for every caller in the indexer module.

    Persistence Standards: `IndexRepository::stats` opens no transaction; it performs no persistence
    of its own and works on values already loaded.

    Parameters: None. `IndexRepository::stats` takes no arguments besides the `&self` receiver.

    Returns: `Result<IndexStats, EngineError>`, carrying `IndexStats` on success or `EngineError`
    when the operation is refused. The caller owns the returned value and may keep it after
    `IndexRepository::stats` ends.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn stats(&self) -> Result<IndexStats, EngineError>;
}
