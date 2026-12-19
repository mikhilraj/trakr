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
- `GraphRepository` gives the same answer for the same inputs as long as the files, stores or
  processes behind it are unchanged

Usage Context:
- called by the graph application services when a request needs graph repository
- not referenced directly by any test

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

    Algorithm: `GraphRepository::load` is a port method whose adapter reads the symbol graph from
    the local SQLite index, so its result depends on that external state as well as on its
    arguments.

    Persistence Rules: `GraphRepository::load` declares no transaction handling; it is a port method
    whose adapter reads the symbol graph from the local SQLite index. This keeps the behaviour of
    `GraphRepository::load` explicit for every caller in the graph module. The graph module turns
    indexed definitions and references into a weighted symbol graph that powers the ranked repo map
    and change impact reports.

    Validation Steps:
    1. Accept the already typed inputs of `GraphRepository::load` as valid by construction.
    2. `GraphRepository::load` applies the same rule on every call, independent of call order

    Side Effects: `GraphRepository::load` is a port method whose adapter reads the symbol graph from
    the local SQLite index.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `GraphRepository::load` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `GraphRepository::load` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `GraphRepository::load` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `GraphRepository::load` is dominated by I/O: it is a port method whose
    adapter reads the symbol graph from the local SQLite index.

    Thread Safety: `GraphRepository::load` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `GraphRepository::load` declares no transaction handling; it is a port
    method whose adapter reads the symbol graph from the local SQLite index. This keeps the
    behaviour of `GraphRepository::load` explicit for every caller in the graph module.

    Persistence Standards: `GraphRepository::load` declares no transaction handling; it is a port
    method whose adapter reads the symbol graph from the local SQLite index.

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
