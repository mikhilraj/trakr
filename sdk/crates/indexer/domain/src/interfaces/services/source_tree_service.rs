use shared_api_domain::EngineError;

use crate::models::value_objects::walked_file::WalkedFile;

/*
Description: The repository's indexable files. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the domain layer, which holds pure types and rules and performs no
I/O. This keeps the behaviour of `SourceTree` explicit for every caller in the indexer module.

Business Rules: `SourceTree` keeps the indexer module rules in one place so every caller applies
them the same way. `SourceTree` gives the same answer for the same inputs as long as the files,
stores or processes behind it are unchanged. This keeps the behaviour of `SourceTree` explicit for
every caller in the indexer module. The indexer module walks the workspace, parses supported source
files with tree-sitter and records their symbols and references in the local index.

Contract Guarantees:
- `SourceTree` never returns a value that breaks the invariants of its own type
- `SourceTree` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `SourceTree` keeps the indexer module rules in one place so every caller applies them the same way
- `SourceTree` gives the same answer for the same inputs as long as the files, stores or processes
  behind it are unchanged

Usage Context:
- called by the indexer application services when a request needs source tree
- not referenced directly by any test

Methods:
- `list_files` - list files
- `read` - read
- `SourceTree` applies the same rule on every call, independent of call order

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
pub trait SourceTree {
    /*
    Description: Every indexable file, ignore rules applied, sorted by path. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the domain layer, which
    holds pure types and rules and performs no I/O.

    Algorithm: `SourceTree::list_files` is a port method whose adapter walks the workspace directory
    tree, so its result depends on that external state as well as on its arguments.

    Business Rules Applied: `SourceTree::list_files` keeps the indexer module rules in one place so
    every caller applies them the same way. `SourceTree::list_files` gives the same answer for the
    same inputs as long as the external state it reads is unchanged.

    Validation Steps: `SourceTree::list_files` performs no runtime validation of its own; the types
    of its inputs already carry every invariant it needs, so invalid values cannot reach it. This
    keeps the behaviour of `SourceTree::list_files` explicit for every caller in the indexer module.

    Side Effects: `SourceTree::list_files` is a port method whose adapter walks the workspace
    directory tree.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `SourceTree::list_files` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `SourceTree::list_files` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `SourceTree::list_files` is dominated by I/O: it is a port method whose
    adapter walks the workspace directory tree.

    Thread Safety: `SourceTree::list_files` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SourceTree::list_files` keeps the indexer module rules in one place so every
    caller applies them the same way. `SourceTree::list_files` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Domain Standards: `SourceTree::list_files` keeps the indexer module rules in one place so every
    caller applies them the same way. `SourceTree::list_files` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Parameters: None. `SourceTree::list_files` takes no arguments besides the `&self` receiver.

    Returns: `Result<Vec<WalkedFile>, EngineError>`, carrying `Vec<WalkedFile>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `SourceTree::list_files` ends.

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
    fn list_files(&self) -> Result<Vec<WalkedFile>, EngineError>;

    /*
    Description: The bytes of a repository-relative path. It belongs to the indexer module, which
    walks the workspace, parses supported source files with tree-sitter and records their symbols
    and references in the local index. It sits in the domain layer, which holds pure types and rules
    and performs no I/O.

    Algorithm: `SourceTree::read` is a port method whose adapter reads a file under the workspace
    root, so its result depends on that external state as well as on its arguments.

    Business Rules Applied: `SourceTree::read` keeps the indexer module rules in one place so every
    caller applies them the same way. `SourceTree::read` gives the same answer for the same inputs
    as long as the external state it reads is unchanged.

    Validation Steps: `SourceTree::read` performs no runtime validation of its own; the types of its
    inputs already carry every invariant it needs, so invalid values cannot reach it. This keeps the
    behaviour of `SourceTree::read` explicit for every caller in the indexer module.

    Side Effects: `SourceTree::read` is a port method whose adapter reads a file under the workspace
    root.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `SourceTree::read` are well-typed values; after a
    successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Post-conditions: Before the call the inputs of `SourceTree::read` are well-typed values; after a
    successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Performance: The cost of `SourceTree::read` is dominated by I/O: it is a port method whose
    adapter reads a file under the workspace root.

    Thread Safety: `SourceTree::read` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SourceTree::read` keeps the indexer module rules in one place so every caller
    applies them the same way. `SourceTree::read` gives the same answer for the same inputs as long
    as the external state it reads is unchanged.

    Domain Standards: `SourceTree::read` keeps the indexer module rules in one place so every caller
    applies them the same way. `SourceTree::read` gives the same answer for the same inputs as long
    as the external state it reads is unchanged.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call; `SourceTree::read`
      reads it without keeping a copy after the call returns

    Returns: `Result<Vec<u8>, EngineError>`, carrying `Vec<u8>` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after
    `SourceTree::read` ends.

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
    fn read(&self, path: &str) -> Result<Vec<u8>, EngineError>;
}
