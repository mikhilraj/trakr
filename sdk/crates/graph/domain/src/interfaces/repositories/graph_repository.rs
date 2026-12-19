use shared_api_domain::EngineError;

use crate::models::aggregates::symbol_graph::SymbolGraph;

/*
Description: Loads the persisted symbol graph. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the domain layer, which holds pure types and rules and performs no I/O.
This keeps the behaviour of `GraphRepository` explicit for every caller in the graph module.

Persistence Rules: `GraphRepository` runs its SQLite statements on the connection it owns; a
multi-statement change runs inside one transaction so a failure leaves no partial write. This keeps
the behaviour of `GraphRepository` explicit for every caller in the graph module. The graph module
turns indexed definitions and references into a weighted symbol graph that powers the ranked repo
map and change impact reports.

Contract Guarantees:
- `GraphRepository` never returns a value that breaks the invariants of its own type
- `GraphRepository` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `GraphRepository` keeps the graph module rules in one place so every caller applies them the same
  way
- `GraphRepository` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Usage Context:
- called by the graph application services when a request needs graph repository
- used in tests to exercise graph repository without the full engine

Methods:
- `load` - load
- `GraphRepository` applies the same rule on every call, independent of call order

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub trait GraphRepository {
    /*
    Description: The method `GraphRepository::load` looks up the value. It belongs to the graph
    module, which turns indexed definitions and references into a weighted symbol graph that powers
    the ranked repo map and change impact reports. It sits in the domain layer, which holds pure
    types and rules and performs no I/O.

    Algorithm: `GraphRepository::load` reads its inputs, applies the graph rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Persistence Rules: `GraphRepository::load` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `GraphRepository::load`
    explicit for every caller in the graph module. The graph module turns indexed definitions and
    references into a weighted symbol graph that powers the ranked repo map and change impact
    reports.

    Validation Steps:
    1. Accept the already typed inputs of `GraphRepository::load` as valid by construction.
    2. `GraphRepository::load` applies the same rule on every call, independent of call order

    Side Effects: None. `GraphRepository::load` is pure.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `GraphRepository::load` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `GraphRepository::load` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `GraphRepository::load` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `GraphRepository::load` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `GraphRepository::load` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `GraphRepository::load` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `GraphRepository::load`
    explicit for every caller in the graph module.

    Persistence Standards: `GraphRepository::load` opens no transaction; it performs no persistence
    of its own and works on values already loaded.

    Parameters: None. `GraphRepository::load` takes no arguments besides the `&self` receiver.

    Returns: `Result<SymbolGraph, EngineError>`, carrying `SymbolGraph` on success or `EngineError`
    when the operation is refused. The caller owns the returned value and may keep it after
    `GraphRepository::load` ends.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn load(&self) -> Result<SymbolGraph, EngineError>;
}
