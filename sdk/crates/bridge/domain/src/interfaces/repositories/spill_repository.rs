use shared_api_domain::EngineError;

use crate::models::entities::spill_record::SpillRecord;
use crate::models::value_objects::spill_hit::SpillHit;

/*
Description: One page of a spilled result. It belongs to the bridge module, which exposes the engine
to coding agents through the command-line interface and the stdio MCP server. It sits in the domain
layer, which holds pure types and rules and performs no I/O. This keeps the behaviour of `SpillPage`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Domain Context:
- `SpillPage` keeps the bridge module rules in one place so every caller applies them the same way
- `SpillPage` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Business Rules:
- `SpillPage` keeps the bridge module rules in one place so every caller applies them the same way
- `SpillPage` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Usage Guidelines:
- called by the bridge application services when a request needs spill page
- not referenced directly by any test

Generics: None. No generic parameters.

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
pub struct SpillPage {
    pub spill_id: String,
    pub tool: String,
    pub page: usize,
    pub pages: usize,
    pub total_bytes: usize,
    pub text: String,
}

/*
Description: The FTS5-indexed spill store. It belongs to the bridge module, which exposes the engine
to coding agents through the command-line interface and the stdio MCP server. It sits in the domain
layer, which holds pure types and rules and performs no I/O. This keeps the behaviour of
`SpillRepository` explicit for every caller in the bridge module.

Persistence Rules: `SpillRepository` runs its SQLite statements on the connection it owns; a
multi-statement change runs inside one transaction so a failure leaves no partial write. This keeps
the behaviour of `SpillRepository` explicit for every caller in the bridge module. The bridge module
exposes the engine to coding agents through the command-line interface and the stdio MCP server.

Contract Guarantees:
- `SpillRepository` never returns a value that breaks the invariants of its own type
- `SpillRepository` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `SpillRepository` keeps the bridge module rules in one place so every caller applies them the same
  way
- `SpillRepository` gives the same answer for the same inputs as long as the files, stores or
  processes behind it are unchanged

Usage Context:
- called by the bridge application services when a request needs spill repository
- used in tests to exercise spill repository without the full engine

Methods:
- `save` - save
- `search` - search
- `page` - page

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
pub trait SpillRepository {
    /*
    Description: The method `SpillRepository::save` updates the value. It belongs to the bridge
    module, which exposes the engine to coding agents through the command-line interface and the
    stdio MCP server. It sits in the domain layer, which holds pure types and rules and performs no
    I/O.

    Algorithm: `SpillRepository::save` is a port method whose adapter writes the record to the local
    SQLite spill store, so its result depends on that external state as well as on its arguments.

    Persistence Rules: `SpillRepository::save` declares no transaction handling; it is a port method
    whose adapter writes the record to the local SQLite spill store. This keeps the behaviour of
    `SpillRepository::save` explicit for every caller in the bridge module. The bridge module
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.

    Validation Steps:
    1. Accept the already typed inputs of `SpillRepository::save` as valid by construction.
    2. `SpillRepository::save` applies the same rule on every call, independent of call order

    Side Effects: `SpillRepository::save` is a port method whose adapter writes the record to the
    local SQLite spill store.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `SpillRepository::save` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `SpillRepository::save` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `SpillRepository::save` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `SpillRepository::save` is dominated by I/O: it is a port method whose
    adapter writes the record to the local SQLite spill store.

    Thread Safety: `SpillRepository::save` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `SpillRepository::save` declares no transaction handling; it is a port
    method whose adapter writes the record to the local SQLite spill store. This keeps the behaviour
    of `SpillRepository::save` explicit for every caller in the bridge module.

    Persistence Standards: `SpillRepository::save` declares no transaction handling; it is a port
    method whose adapter writes the record to the local SQLite spill store.

    Parameters:
    - `record` - the record of type `&SpillRecord`, borrowed for the duration of the call;
      `SpillRepository::save` reads it without keeping a copy after the call returns

    Returns: `Result<(), EngineError>`, carrying `()` on success or `EngineError` when the operation
    is refused. The caller owns the returned value and may keep it after `SpillRepository::save`
    ends.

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
    fn save(&self, record: &SpillRecord) -> Result<(), EngineError>;

    /*
    Description: The method `SpillRepository::search` looks up the value. It belongs to the bridge
    module, which exposes the engine to coding agents through the command-line interface and the
    stdio MCP server. It sits in the domain layer, which holds pure types and rules and performs no
    I/O.

    Algorithm: `SpillRepository::search` is a port method whose adapter reads the local SQLite spill
    store, so its result depends on that external state as well as on its arguments.

    Persistence Rules: `SpillRepository::search` declares no transaction handling; it is a port
    method whose adapter reads the local SQLite spill store. This keeps the behaviour of
    `SpillRepository::search` explicit for every caller in the bridge module. The bridge module
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.

    Validation Steps:
    1. Accept the already typed inputs of `SpillRepository::search` as valid by construction.
    2. `SpillRepository::search` applies the same rule on every call, independent of call order

    Side Effects: `SpillRepository::search` is a port method whose adapter reads the local SQLite
    spill store.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `SpillRepository::search` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `SpillRepository::search` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `SpillRepository::search` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `SpillRepository::search` is dominated by I/O: it is a port method
    whose adapter reads the local SQLite spill store.

    Thread Safety: `SpillRepository::search` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `SpillRepository::search` declares no transaction handling; it is a port
    method whose adapter reads the local SQLite spill store. This keeps the behaviour of
    `SpillRepository::search` explicit for every caller in the bridge module.

    Persistence Standards: `SpillRepository::search` declares no transaction handling; it is a port
    method whose adapter reads the local SQLite spill store.

    Parameters:
    - `query` - the query of type `&str`, borrowed for the duration of the call
    - `spill_id` - the spill id of type `Option<&str>`, taken by value
    - `limit` - the limit of type `usize`, taken by value

    Returns: `Result<Vec<SpillHit>, EngineError>`, carrying `Vec<SpillHit>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `SpillRepository::search` ends.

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
    fn search(
        &self,
        query: &str,
        spill_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SpillHit>, EngineError>;

    /*
    Description: The method `SpillRepository::page` computes the page result from its arguments. It
    belongs to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the domain layer, which holds pure types and
    rules and performs no I/O.

    Algorithm: `SpillRepository::page` is a port method whose adapter reads the local SQLite spill
    store, so its result depends on that external state as well as on its arguments.

    Persistence Rules: `SpillRepository::page` declares no transaction handling; it is a port method
    whose adapter reads the local SQLite spill store. This keeps the behaviour of
    `SpillRepository::page` explicit for every caller in the bridge module. The bridge module
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.

    Validation Steps:
    1. Accept the already typed inputs of `SpillRepository::page` as valid by construction.
    2. `SpillRepository::page` applies the same rule on every call, independent of call order

    Side Effects: `SpillRepository::page` is a port method whose adapter reads the local SQLite
    spill store.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `SpillRepository::page` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `SpillRepository::page` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `SpillRepository::page` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `SpillRepository::page` is dominated by I/O: it is a port method whose
    adapter reads the local SQLite spill store.

    Thread Safety: `SpillRepository::page` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `SpillRepository::page` declares no transaction handling; it is a port
    method whose adapter reads the local SQLite spill store. This keeps the behaviour of
    `SpillRepository::page` explicit for every caller in the bridge module.

    Persistence Standards: `SpillRepository::page` declares no transaction handling; it is a port
    method whose adapter reads the local SQLite spill store.

    Parameters:
    - `spill_id` - the spill id of type `&str`, borrowed for the duration of the call
    - `page` - the page of type `usize`, taken by value

    Returns: `Result<Option<SpillPage>, EngineError>`, carrying `Option<SpillPage>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `SpillRepository::page` ends.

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
    fn page(&self, spill_id: &str, page: usize) -> Result<Option<SpillPage>, EngineError>;
}
