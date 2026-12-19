use shared_api_domain::{ByteSpan, SymbolKind};

/*
Purpose: A definition the planner may keep or fold. It belongs to the folder module, which folds
source files into token-budgeted outlines that an agent can expand back to the exact original text.
It sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps the
behaviour of `FoldRegion` explicit for every caller in the folder module. The folder module folds
source files into token-budgeted outlines that an agent can expand back to the exact original text.

Immutability: `FoldRegion` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Equality: `FoldRegion` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `FoldRegion` performs no validation of its own.

Business Rules:
- `FoldRegion` keeps the folder module rules in one place so every caller applies them the same way
- `FoldRegion` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `FoldRegion` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `FoldRegion` has `name` (`String`), `kind` (`SymbolKind`), `signature` (`String`), `span`
(`ByteSpan`), `start_line` (`u32`), `end_line` (`u32`), `calls` (`Vec<String>`), `container`
(`Option<String>`).

Methods:
- `FoldRegion` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `FoldRegion`
- `Clone` derived for `FoldRegion`
- `PartialEq` derived for `FoldRegion`
- `Eq` derived for `FoldRegion`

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
pub struct FoldRegion {
    pub name: String,
    pub kind: SymbolKind,
    pub signature: String,
    pub span: ByteSpan,
    pub start_line: u32,
    pub end_line: u32,
    /// Names called from inside the region (nested definitions included).
    pub calls: Vec<String>,
    /// Name of the enclosing definition, if any.
    pub container: Option<String>,
}
