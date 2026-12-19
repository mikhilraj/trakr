use shared_api_domain::EdgeKind;

/*
Purpose: An unresolved by-name reference - a call target or an imported path. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the domain layer, which holds
pure types and rules and performs no I/O. This keeps the behaviour of `Reference` explicit for every
caller in the indexer module. The indexer module walks the workspace, parses supported source files
with tree-sitter and records their symbols and references in the local index.

Immutability: `Reference` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Equality: `Reference` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `Reference` performs no validation of its own.

Business Rules:
- `Reference` keeps the indexer module rules in one place so every caller applies them the same way
- `Reference` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `Reference` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `Reference` has `name` (`String`), `kind` (`EdgeKind`), `line` (`u32`), `from_symbol`
(`Option<usize>`). Each field is set once at construction and read through the value afterwards.

Methods:
- `Reference` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `Reference`
- `Clone` derived for `Reference`
- `PartialEq` derived for `Reference`
- `Eq` derived for `Reference`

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
pub struct Reference {
    /// The callee's simple name, or the imported path text.
    pub name: String,
    pub kind: EdgeKind,
    pub line: u32,
    /// Index of the innermost enclosing symbol, `None` at file level.
    pub from_symbol: Option<usize>,
}
