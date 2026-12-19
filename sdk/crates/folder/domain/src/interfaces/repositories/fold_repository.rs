use shared_api_domain::EngineError;

use crate::models::entities::fold_record::FoldRecord;

/*
Description: Persists folds so they can be expanded later. It belongs to the folder module, which
folds source files into token-budgeted outlines that an agent can expand back to the exact original
text. It sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps
the behaviour of `FoldRepository` explicit for every caller in the folder module.

Persistence Rules: `FoldRepository` runs its SQLite statements on the connection it owns; a
multi-statement change runs inside one transaction so a failure leaves no partial write. This keeps
the behaviour of `FoldRepository` explicit for every caller in the folder module. The folder module
folds source files into token-budgeted outlines that an agent can expand back to the exact original
text.

Contract Guarantees:
- `FoldRepository` never returns a value that breaks the invariants of its own type
- `FoldRepository` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `FoldRepository` keeps the folder module rules in one place so every caller applies them the same
  way
- `FoldRepository` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Usage Context:
- called by the folder application services when a request needs fold repository
- used in tests to exercise fold repository without the full engine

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
    module, which folds source files into token-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Algorithm: `FoldRepository::save` reads its inputs, applies the folder rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Persistence Rules: `FoldRepository::save` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `FoldRepository::save`
    explicit for every caller in the folder module. The folder module folds source files into
    token-budgeted outlines that an agent can expand back to the exact original text.

    Validation Steps:
    1. Accept the already typed inputs of `FoldRepository::save` as valid by construction.
    2. `FoldRepository::save` applies the same rule on every call, independent of call order

    Side Effects: None. `FoldRepository::save` is pure.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `FoldRepository::save` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `FoldRepository::save` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `FoldRepository::save` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `FoldRepository::save` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `FoldRepository::save` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `FoldRepository::save` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `FoldRepository::save`
    explicit for every caller in the folder module.

    Persistence Standards: `FoldRepository::save` opens no transaction; it performs no persistence
    of its own and works on values already loaded.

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
    module, which folds source files into token-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Algorithm: `FoldRepository::get` reads its inputs, applies the folder rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    Persistence Rules: `FoldRepository::get` opens no transaction; it performs no persistence of its
    own and works on values already loaded. This keeps the behaviour of `FoldRepository::get`
    explicit for every caller in the folder module. The folder module folds source files into
    token-budgeted outlines that an agent can expand back to the exact original text.

    Validation Steps:
    1. Accept the already typed inputs of `FoldRepository::get` as valid by construction.
    2. `FoldRepository::get` applies the same rule on every call, independent of call order

    Side Effects: None. `FoldRepository::get` is pure.

    Persistence Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request
    - `FoldRepository::get` applies the same rule on every call, independent of call order

    Pre-conditions: Before the call the inputs of `FoldRepository::get` are well-typed values; after
    a successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Post-conditions: Before the call the inputs of `FoldRepository::get` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `FoldRepository::get` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `FoldRepository::get` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Persistence Impact: `FoldRepository::get` opens no transaction; it performs no persistence of
    its own and works on values already loaded. This keeps the behaviour of `FoldRepository::get`
    explicit for every caller in the folder module.

    Persistence Standards: `FoldRepository::get` opens no transaction; it performs no persistence of
    its own and works on values already loaded.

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
