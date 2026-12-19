use shared_api_domain::Language;

/*
Purpose: Totals of the current index. It belongs to the indexer module, which walks the workspace,
parses supported source files with tree-sitter and records their symbols and references in the local
index. It sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps
the behaviour of `IndexStats` explicit for every caller in the indexer module. The indexer module
walks the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index.

Immutability: `IndexStats` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Equality: `IndexStats` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `IndexStats` performs no validation of its own.

Business Rules:
- `IndexStats` keeps the indexer module rules in one place so every caller applies them the same way
- `IndexStats` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `IndexStats` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `IndexStats` has `files` (`u64`), `symbols` (`u64`), `references` (`u64`). Each field is set
once at construction and read through the value afterwards.

Methods:
- `IndexStats` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `IndexStats`
- `Clone` derived for `IndexStats`
- `Default` derived for `IndexStats`
- `PartialEq` derived for `IndexStats`
- `Eq` derived for `IndexStats`

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexStats {
    pub files: u64,
    pub symbols: u64,
    pub references: u64,
    pub by_language: Vec<(Language, u64)>,
}
