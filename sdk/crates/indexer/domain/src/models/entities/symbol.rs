use shared_api_domain::{ByteSpan, SymbolKind};

/*
Purpose: A definition extracted from a source file. It belongs to the indexer module, which walks
the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O. This keeps the behaviour of `Symbol` explicit for every caller in the indexer
module. The indexer module walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Identity: `Symbol` hands out owned values or shared borrows only; no setter mutates a stored value
after construction, and two values with equal fields compare equal.

Belongs To: `Symbol` has the belongs to expected of the indexer domain layer and adds no special
behaviour of its own.

Business Rules:
- `Symbol` keeps the indexer module rules in one place so every caller applies them the same way
- `Symbol` stays deterministic for the same inputs so repeated agent requests give the same answer

Invariants:
- every `Symbol` value is built with all of its fields set, so no half-initialised value exists
- `Symbol` is changed only through its own methods, which keep its fields consistent

Lifecycle: `Symbol` is built once with all its fields and then used read-only until it is dropped;
it holds no state machine of its own.

Fields: `Symbol` has `name` (`String`), `kind` (`SymbolKind`), `span` (`ByteSpan`), `start_line`
(`u32`), `end_line` (`u32`), `signature` (`String`), `doc` (`String`), `is_public` (`bool`),
`is_test` (`bool`), `parent` (`Option<usize>`).

Methods:
- `Symbol` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `Symbol`
- `Clone` derived for `Symbol`
- `PartialEq` derived for `Symbol`
- `Eq` derived for `Symbol`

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
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    /// The whole definition node, attributes and doc comments excluded.
    pub span: ByteSpan,
    /// 1-based inclusive line range.
    pub start_line: u32,
    pub end_line: u32,
    /// The declaration head on one line, e.g. `pub fn parse(src: &str) -> Ast`.
    pub signature: String,
    /// The cleaned doc comment or docstring, empty when absent.
    pub doc: String,
    pub is_public: bool,
    pub is_test: bool,
    /// Index of the enclosing symbol in the same extract (class, impl, module).
    pub parent: Option<usize>,
}
