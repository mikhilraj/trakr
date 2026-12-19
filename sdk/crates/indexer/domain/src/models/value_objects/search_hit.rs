use shared_api_domain::{Language, SymbolKind};

/*
Purpose: One full-text search result. It belongs to the indexer module, which walks the workspace,
parses supported source files with tree-sitter and records their symbols and references in the local
index. It sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps
the behaviour of `SearchHit` explicit for every caller in the indexer module. The indexer module
walks the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index.

Immutability: `SearchHit` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Equality: `SearchHit` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `SearchHit` performs no validation of its own.

Business Rules:
- `SearchHit` keeps the indexer module rules in one place so every caller applies them the same way
- `SearchHit` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `SearchHit` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `SearchHit` has `path` (`String`), `language` (`Language`), `name` (`String`), `kind`
(`SymbolKind`), `start_line` (`u32`), `end_line` (`u32`), `signature` (`String`), `doc` (`String`),
`score` (`f64`).

Methods:
- `SearchHit` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `SearchHit`
- `Clone` derived for `SearchHit`
- `PartialEq` derived for `SearchHit`

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub path: String,
    pub language: Language,
    pub name: String,
    pub kind: SymbolKind,
    pub start_line: u32,
    pub end_line: u32,
    pub signature: String,
    pub doc: String,
    /// BM25 relevance; higher is better.
    pub score: f64,
}
