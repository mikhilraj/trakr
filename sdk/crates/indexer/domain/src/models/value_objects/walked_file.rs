use shared_api_domain::Language;

/*
Purpose: A candidate file produced by the source tree walk. It belongs to the indexer module, which
walks the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O. This keeps the behaviour of `WalkedFile` explicit for every caller in the indexer
module. The indexer module walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Immutability: `WalkedFile` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Equality: `WalkedFile` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `WalkedFile` performs no validation of its own.

Business Rules:
- `WalkedFile` keeps the indexer module rules in one place so every caller applies them the same way
- `WalkedFile` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `WalkedFile` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `WalkedFile` has `path` (`String`), `language` (`Language`), `size` (`u64`). Each field is
set once at construction and read through the value afterwards.

Methods:
- `WalkedFile` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `WalkedFile`
- `Clone` derived for `WalkedFile`
- `PartialEq` derived for `WalkedFile`
- `Eq` derived for `WalkedFile`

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
pub struct WalkedFile {
    pub path: String,
    pub language: Language,
    pub size: u64,
}
