use shared_api_domain::{EngineError, Language};

use crate::models::value_objects::file_extract::FileExtract;

/*
Description: Parses one source file into symbols and references. It belongs to the indexer module,
which walks the workspace, parses supported source files with tree-sitter and records their symbols
and references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O. This keeps the behaviour of `SourceParser` explicit for every caller in the indexer
module.

Business Rules: `SourceParser` keeps the indexer module rules in one place so every caller applies
them the same way. `SourceParser` stays deterministic for the same inputs so repeated agent requests
give the same answer. This keeps the behaviour of `SourceParser` explicit for every caller in the
indexer module. The indexer module walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index.

Contract Guarantees:
- `SourceParser` never returns a value that breaks the invariants of its own type
- `SourceParser` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `SourceParser` keeps the indexer module rules in one place so every caller applies them the same
  way
- `SourceParser` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Usage Context:
- called by the indexer application services when a request needs source parser
- used in tests to exercise source parser without the full engine

Methods:
- `parse` - parse
- `SourceParser` applies the same rule on every call, independent of call order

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
pub trait SourceParser {
    /*
    Description: The method `SourceParser::parse` parses the input. It belongs to the indexer
    module, which walks the workspace, parses supported source files with tree-sitter and records
    their symbols and references in the local index. It sits in the domain layer, which holds pure
    types and rules and performs no I/O.

    Algorithm: `SourceParser::parse` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied: `SourceParser::parse` keeps the indexer module rules in one place so
    every caller applies them the same way. `SourceParser::parse` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Validation Steps: `SourceParser::parse` performs no runtime validation of its own; the types of
    its inputs already carry every invariant it needs, so invalid values cannot reach it. This keeps
    the behaviour of `SourceParser::parse` explicit for every caller in the indexer module.

    Side Effects: None. `SourceParser::parse` is pure.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `SourceParser::parse` are well-typed values; after
    a successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Post-conditions: Before the call the inputs of `SourceParser::parse` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `SourceParser::parse` runs in time linear in the length of the source file it
    parses with tree-sitter.

    Thread Safety: `SourceParser::parse` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SourceParser::parse` keeps the indexer module rules in one place so every
    caller applies them the same way. `SourceParser::parse` stays deterministic for the same inputs
    so repeated agent requests give the same answer.

    Domain Standards: `SourceParser::parse` keeps the indexer module rules in one place so every
    caller applies them the same way. `SourceParser::parse` stays deterministic for the same inputs
    so repeated agent requests give the same answer.

    Parameters:
    - `language` - the language of type `Language`, taken by value
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `source` - the source of type `&[u8]`, borrowed for the duration of the call

    Returns: `Result<FileExtract, EngineError>`, carrying `FileExtract` on success or `EngineError`
    when the operation is refused. The caller owns the returned value and may keep it after
    `SourceParser::parse` ends.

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
    fn parse(
        &self,
        language: Language,
        path: &str,
        source: &[u8],
    ) -> Result<FileExtract, EngineError>;
}
