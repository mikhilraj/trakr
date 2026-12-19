use shared_api_domain::EngineError;

/*
Description: Reads repository files by relative path. It belongs to the folder module, which folds
source files into byte-budgeted outlines that an agent can expand back to the exact original text.
It sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps the
behaviour of `WorkspaceFiles` explicit for every caller in the folder module.

Business Rules: `WorkspaceFiles` keeps the folder module rules in one place so every caller applies
them the same way. `WorkspaceFiles` gives the same answer for the same inputs as long as the files,
stores or processes behind it are unchanged. This keeps the behaviour of `WorkspaceFiles` explicit
for every caller in the folder module. The folder module folds source files into byte-budgeted
outlines that an agent can expand back to the exact original text.

Contract Guarantees:
- `WorkspaceFiles` never returns a value that breaks the invariants of its own type
- `WorkspaceFiles` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `WorkspaceFiles` keeps the folder module rules in one place so every caller applies them the same
  way
- `WorkspaceFiles` gives the same answer for the same inputs as long as the files, stores or
  processes behind it are unchanged

Usage Context:
- called by the folder application services when a request needs workspace files
- not referenced directly by any test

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
    module, which folds source files into byte-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Algorithm: `WorkspaceFiles::read` is a port method whose adapter reads a file under the
    workspace root, so its result depends on that external state as well as on its arguments.

    Business Rules Applied: `WorkspaceFiles::read` keeps the folder module rules in one place so
    every caller applies them the same way. `WorkspaceFiles::read` gives the same answer for the
    same inputs as long as the external state it reads is unchanged.

    Validation Steps: `WorkspaceFiles::read` performs no runtime validation of its own; the types of
    its inputs already carry every invariant it needs, so invalid values cannot reach it. This keeps
    the behaviour of `WorkspaceFiles::read` explicit for every caller in the folder module.

    Side Effects: `WorkspaceFiles::read` is a port method whose adapter reads a file under the
    workspace root.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `WorkspaceFiles::read` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `WorkspaceFiles::read` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `WorkspaceFiles::read` is dominated by I/O: it is a port method whose
    adapter reads a file under the workspace root.

    Thread Safety: `WorkspaceFiles::read` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `WorkspaceFiles::read` keeps the folder module rules in one place so every
    caller applies them the same way. `WorkspaceFiles::read` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Domain Standards: `WorkspaceFiles::read` keeps the folder module rules in one place so every
    caller applies them the same way. `WorkspaceFiles::read` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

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
