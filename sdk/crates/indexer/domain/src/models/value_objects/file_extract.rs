use super::reference::Reference;
use crate::models::entities::symbol::Symbol;

/*
Purpose: Everything extracted from one file. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the domain layer, which holds pure types and rules and performs no
I/O. This keeps the behaviour of `FileExtract` explicit for every caller in the indexer module. The
indexer module walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index.

Immutability: `FileExtract` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Equality: `FileExtract` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `FileExtract` performs no validation of its own.

Business Rules:
- `FileExtract` keeps the indexer module rules in one place so every caller applies them the same
  way
- `FileExtract` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `FileExtract` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `FileExtract` has `symbols` (`Vec<Symbol>`), `references` (`Vec<Reference>`). Each field is
set once at construction and read through the value afterwards.

Methods:
- `calls_from` - calls from
- `FileExtract` applies the same rule on every call, independent of call order

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `FileExtract`
- `Clone` derived for `FileExtract`
- `Default` derived for `FileExtract`
- `PartialEq` derived for `FileExtract`
- `Eq` derived for `FileExtract`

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
pub struct FileExtract {
    pub symbols: Vec<Symbol>,
    pub references: Vec<Reference>,
}

impl FileExtract {
    /*
    Purpose: Names called from inside symbol `index` (its nested symbols included). It belongs to
    the indexer module, which walks the workspace, parses supported source files with tree-sitter
    and records their symbols and references in the local index. It sits in the domain layer, which
    holds pure types and rules and performs no I/O.

    Immutability: `FileExtract::calls_from` hands out owned values or shared borrows only; no setter
    mutates a stored value after construction, and two values with equal fields compare equal.

    Business Rules:
    - `FileExtract::calls_from` keeps the indexer module rules in one place so every caller applies
      them the same way
    - `FileExtract::calls_from` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Parameters:
    - `index` - the index of type `usize`, taken by value

    Return Value: `Vec<&str>`, owned by the caller. The caller owns the returned value and may keep
    it after `FileExtract::calls_from` ends.

    Value Object Pattern: `FileExtract::calls_from` hands out owned values or shared borrows only;
    no setter mutates a stored value after construction, and two values with equal fields compare
    equal.

    Validation:
    1. Check `i == index` and take the early branch when it holds.

    Error Conditions: None. `FileExtract::calls_from` cannot fail.

    Edge Cases:
    - empty input to `FileExtract::calls_from` yields an empty result rather than an error
    - repeated calls to `FileExtract::calls_from` with the same input give the same result

    Dependencies:
    - `FileExtract::calls_from` - the only item this section concerns

    Invariants Maintained:
    - `FileExtract::calls_from` never returns a value that breaks the invariants of its own type
    - `FileExtract::calls_from` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `FileExtract::calls_from` runs in time linear in the size of its
    input collections and allocates only the values it returns.

    Thread Safety: `FileExtract::calls_from` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Usage Example: Call `FileExtract::calls_from` from the indexer services with already validated
    inputs and use the result directly.

    Related Methods:
    - `FileExtract::calls_from` - the only item this section concerns

    Domain Standards: `FileExtract::calls_from` keeps the indexer module rules in one place so every
    caller applies them the same way. `FileExtract::calls_from` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `FileExtract::calls_from` yields an empty result rather than an error
    - repeated calls to `FileExtract::calls_from` with the same input give the same result

    Business Impact: `FileExtract::calls_from` keeps the indexer module rules in one place so every
    caller applies them the same way. `FileExtract::calls_from` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn calls_from(&self, index: usize) -> Vec<&str> {
        self.references
            .iter()
            .filter(|r| r.kind == shared_api_domain::EdgeKind::Calls)
            .filter(|r| {
                let mut cursor = r.from_symbol;
                while let Some(i) = cursor {
                    if i == index {
                        return true;
                    }
                    cursor = self.symbols.get(i).and_then(|s| s.parent);
                }
                false
            })
            .map(|r| r.name.as_str())
            .collect()
    }
}
