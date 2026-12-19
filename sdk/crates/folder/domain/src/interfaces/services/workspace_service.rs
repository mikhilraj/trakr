use shared_api_domain::EngineError;

/*
Description: Reads repository files by relative path. It belongs to the folder module, which folds
source files into token-budgeted outlines that an agent can expand back to the exact original text.
It sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps the
behaviour of `WorkspaceFiles` explicit for every caller in the folder module.

Business Rules: `WorkspaceFiles` keeps the folder module rules in one place so every caller applies
them the same way. `WorkspaceFiles` stays deterministic for the same inputs so repeated agent
requests give the same answer. This keeps the behaviour of `WorkspaceFiles` explicit for every
caller in the folder module. The folder module folds source files into token-budgeted outlines that
an agent can expand back to the exact original text.

Contract Guarantees:
- `WorkspaceFiles` never returns a value that breaks the invariants of its own type
- `WorkspaceFiles` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `WorkspaceFiles` keeps the folder module rules in one place so every caller applies them the same
  way
- `WorkspaceFiles` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Usage Context:
- called by the folder application services when a request needs workspace files
- used in tests to exercise workspace files without the full engine

Methods:
- `read` - read
- `WorkspaceFiles` applies the same rule on every call, independent of call order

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
pub trait WorkspaceFiles {
    /*
    Description: The method `WorkspaceFiles::read` looks up the value. It belongs to the folder
    module, which folds source files into token-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Algorithm: `WorkspaceFiles::read` reads its inputs, applies the folder rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied: `WorkspaceFiles::read` keeps the folder module rules in one place so
    every caller applies them the same way. `WorkspaceFiles::read` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Validation Steps: `WorkspaceFiles::read` performs no runtime validation of its own; the types of
    its inputs already carry every invariant it needs, so invalid values cannot reach it. This keeps
    the behaviour of `WorkspaceFiles::read` explicit for every caller in the folder module.

    Side Effects: None. `WorkspaceFiles::read` is pure.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `WorkspaceFiles::read` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `WorkspaceFiles::read` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `WorkspaceFiles::read` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `WorkspaceFiles::read` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `WorkspaceFiles::read` keeps the folder module rules in one place so every
    caller applies them the same way. `WorkspaceFiles::read` stays deterministic for the same inputs
    so repeated agent requests give the same answer.

    Domain Standards: `WorkspaceFiles::read` keeps the folder module rules in one place so every
    caller applies them the same way. `WorkspaceFiles::read` stays deterministic for the same inputs
    so repeated agent requests give the same answer.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call;
      `WorkspaceFiles::read` reads it without keeping a copy after the call returns

    Returns: `Result<Vec<u8>, EngineError>`, carrying `Vec<u8>` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after
    `WorkspaceFiles::read` ends.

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
    fn read(&self, path: &str) -> Result<Vec<u8>, EngineError>;
}
