/*
Purpose: The local, offline source of one locked package. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. It sits in the domain layer, which holds pure types and rules and performs
no I/O. This keeps the behaviour of `PackageSource` explicit for every caller in the deps module.
The deps module resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access. The surrounding crate sits in the domain layer, which
holds pure types and rules and performs no I/O.

Immutability: `PackageSource` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Equality: `PackageSource` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `PackageSource` performs no validation of its own.

Business Rules:
- `PackageSource` keeps the deps module rules in one place so every caller applies them the same way
- `PackageSource` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `PackageSource` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `PackageSource` has `root` (`String`), `files` (`Vec<String>`). Each field is set once at
construction and read through the value afterwards.

Methods:
- `PackageSource` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `PackageSource`
- `Clone` derived for `PackageSource`
- `PartialEq` derived for `PackageSource`
- `Eq` derived for `PackageSource`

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
pub struct PackageSource {
    /// The package root directory (absolute path).
    pub root: String,
    /// Source files to extract, absolute paths under `root`.
    pub files: Vec<String>,
}
