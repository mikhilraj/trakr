use shared_api_domain::SymbolKind;

/*
Purpose: One public API item of a dependency. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the domain layer, which holds pure types and rules and performs no I/O.
This keeps the behaviour of `ApiItem` explicit for every caller in the deps module. The deps module
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. The surrounding crate sits in the domain layer, which holds pure types and
rules and performs no I/O.

Immutability: `ApiItem` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Equality: `ApiItem` hands out owned values or shared borrows only; no setter mutates a stored value
after construction, and two values with equal fields compare equal.

Validation Rules: None. `ApiItem` performs no validation of its own.

Business Rules:
- `ApiItem` keeps the deps module rules in one place so every caller applies them the same way
- `ApiItem` stays deterministic for the same inputs so repeated agent requests give the same answer

Construction: `ApiItem` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `ApiItem` has `path` (`String`), `name` (`String`), `kind` (`SymbolKind`), `line` (`u32`),
`signature` (`String`), `doc` (`String`). Each field is set once at construction and read through
the value afterwards.

Methods:
- `ApiItem` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `ApiItem`
- `Clone` derived for `ApiItem`
- `PartialEq` derived for `ApiItem`
- `Eq` derived for `ApiItem`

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
pub struct ApiItem {
    /// Path relative to the package root.
    pub path: String,
    pub name: String,
    pub kind: SymbolKind,
    pub line: u32,
    pub signature: String,
    pub doc: String,
}
