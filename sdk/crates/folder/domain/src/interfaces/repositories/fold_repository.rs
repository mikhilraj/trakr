use shared_api_domain::EngineError;

use crate::models::entities::fold_record::FoldRecord;

/*
Description: Persists folds so they can be expanded later. It belongs to the folder module, which
folds source files into byte-budgeted outlines that an agent can expand back to the exact original
text. It sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps
the behaviour of `FoldRepository` explicit for every caller in the folder module.

Persistence Rules: `FoldRepository` runs its SQLite statements on the connection it owns; a
multi-statement change runs inside one transaction so a failure leaves no partial write. This keeps
the behaviour of `FoldRepository` explicit for every caller in the folder module. The folder module
folds source files into byte-budgeted outlines that an agent can expand back to the exact original
text.

Contract Guarantees:
- `FoldRepository` never returns a value that breaks the invariants of its own type
- `FoldRepository` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `FoldRepository` keeps the folder module rules in one place so every caller applies them the same
  way
- `FoldRepository` gives the same answer for the same inputs as long as the files, stores or
  processes behind it are unchanged

Usage Context:
- called by the folder application services when a request needs fold repository
- not referenced directly by any test

Methods:
- `save` - save
- `get` - get
- `FoldRepository` applies the same rule on every call, independent of call order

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
pub trait FoldRepository {
    /*
    Description: The method `FoldRepository::save` updates the value. It belongs to the folder
    module, which folds source files into byte-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Algorithm: `FoldRepository::save` is a port method whose adapter writes the fold to the local
    SQLite fold store, so its result depends on that external state as well as on its arguments.

    Persistence Rules: `FoldRepository::save` declares no transaction handling; it is a port method
    whose adapter writes the fold to the local SQLite fold store. This keeps the behaviour of
    `FoldRepository::save` explicit for every caller in the folder module. The folder module folds
    source files into byte-budgeted outlines that an agent can expand back to the exact original
    text.

    Validation Steps:
    1. Accept the already typed inputs of `FoldRepository::save` as valid by construction.
    2. `FoldRepository::save` applies the same rule on every call, independent of call order

    Side Effects: `FoldRepository::save` is a port method whose adapter writes the fold to the local
    SQLite fold store.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `FoldRepository::save` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `FoldRepository::save` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `FoldRepository::save` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `FoldRepository::save` is dominated by I/O: it is a port method whose
    adapter writes the fold to the local SQLite fold store.

    Thread Safety: `FoldRepository::save` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `FoldRepository::save` declares no transaction handling; it is a port method
    whose adapter writes the fold to the local SQLite fold store. This keeps the behaviour of
    `FoldRepository::save` explicit for every caller in the folder module.

    Persistence Standards: `FoldRepository::save` declares no transaction handling; it is a port
    method whose adapter writes the fold to the local SQLite fold store.

    Parameters:
    - `folds` - the folds of type `&[FoldRecord]`, borrowed for the duration of the call;
      `FoldRepository::save` reads it without keeping a copy after the call returns

    Returns: `Result<(), EngineError>`, carrying `()` on success or `EngineError` when the operation
    is refused. The caller owns the returned value and may keep it after `FoldRepository::save`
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
    fn save(&self, folds: &[FoldRecord]) -> Result<(), EngineError>;

    /*
    Description: The method `FoldRepository::get` looks up the value. It belongs to the folder
    module, which folds source files into byte-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Algorithm: `FoldRepository::get` is a port method whose adapter reads the local SQLite fold
    store, so its result depends on that external state as well as on its arguments.

    Persistence Rules: `FoldRepository::get` declares no transaction handling; it is a port method
    whose adapter reads the local SQLite fold store. This keeps the behaviour of
    `FoldRepository::get` explicit for every caller in the folder module. The folder module folds
    source files into byte-budgeted outlines that an agent can expand back to the exact original
    text.

    Validation Steps:
    1. Accept the already typed inputs of `FoldRepository::get` as valid by construction.
    2. `FoldRepository::get` applies the same rule on every call, independent of call order

    Side Effects: `FoldRepository::get` is a port method whose adapter reads the local SQLite fold
    store.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `FoldRepository::get` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `FoldRepository::get` are well-typed values; after
    a successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Post-conditions: Before the call the inputs of `FoldRepository::get` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `FoldRepository::get` is dominated by I/O: it is a port method whose
    adapter reads the local SQLite fold store.

    Thread Safety: `FoldRepository::get` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `FoldRepository::get` declares no transaction handling; it is a port method
    whose adapter reads the local SQLite fold store. This keeps the behaviour of
    `FoldRepository::get` explicit for every caller in the folder module.

    Persistence Standards: `FoldRepository::get` declares no transaction handling; it is a port
    method whose adapter reads the local SQLite fold store.

    Parameters:
    - `id` - the id of type `&str`, borrowed for the duration of the call; `FoldRepository::get`
      reads it without keeping a copy after the call returns

    Returns: `Result<Option<FoldRecord>, EngineError>`, carrying `Option<FoldRecord>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `FoldRepository::get` ends.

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
    fn get(&self, id: &str) -> Result<Option<FoldRecord>, EngineError>;
}
