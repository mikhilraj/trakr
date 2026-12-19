use shared_api_domain::{ContentHash, Language};

/*
Purpose: One indexed source file, identified by its repository-relative `/`-separated path. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the domain
layer, which holds pure types and rules and performs no I/O. This keeps the behaviour of
`SourceFile` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Identity: `SourceFile` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Belongs To: `SourceFile` has the belongs to expected of the indexer domain layer and adds no special
behaviour of its own.

Business Rules:
- `SourceFile` keeps the indexer module rules in one place so every caller applies them the same way
- `SourceFile` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Invariants:
- every `SourceFile` value is built with all of its fields set, so no half-initialised value exists
- `SourceFile` is changed only through its own methods, which keep its fields consistent

Lifecycle: `SourceFile` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `SourceFile` has `path` (`String`), `language` (`Language`), `hash` (`ContentHash`), `size`
(`u64`). Each field is set once at construction and read through the value afterwards.

Methods:
- `SourceFile` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `SourceFile`
- `Clone` derived for `SourceFile`
- `PartialEq` derived for `SourceFile`
- `Eq` derived for `SourceFile`

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    pub path: String,
    pub language: Language,
    pub hash: ContentHash,
    pub size: u64,
}
