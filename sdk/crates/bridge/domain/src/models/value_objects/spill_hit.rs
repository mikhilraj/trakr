/*
Purpose: A full-text match inside a spilled result. It belongs to the bridge module, which exposes
the engine to coding agents through the command-line interface and the stdio MCP server. It sits in
the domain layer, which holds pure types and rules and performs no I/O. This keeps the behaviour of
`SpillHit` explicit for every caller in the bridge module. The bridge module exposes the engine to
coding agents through the command-line interface and the stdio MCP server. The surrounding crate
sits in the domain layer, which holds pure types and rules and performs no I/O.

Immutability: `SpillHit` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Equality: `SpillHit` hands out owned values or shared borrows only; no setter mutates a stored value
after construction, and two values with equal fields compare equal.

Validation Rules: None. `SpillHit` performs no validation of its own.

Business Rules:
- `SpillHit` keeps the bridge module rules in one place so every caller applies them the same way
- `SpillHit` stays deterministic for the same inputs so repeated agent requests give the same answer

Construction: `SpillHit` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `SpillHit` has `spill_id` (`String`), `tool` (`String`), `page` (`usize`), `snippet`
(`String`), `score` (`f64`). Each field is set once at construction and read through the value
afterwards.

Methods:
- `SpillHit` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `SpillHit`
- `Clone` derived for `SpillHit`
- `PartialEq` derived for `SpillHit`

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
pub struct SpillHit {
    pub spill_id: String,
    pub tool: String,
    pub page: usize,
    pub snippet: String,
    pub score: f64,
}
