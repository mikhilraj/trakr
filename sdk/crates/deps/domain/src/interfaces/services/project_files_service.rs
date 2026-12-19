use shared_api_domain::EngineError;

/*
Description: Reads the project's lockfiles. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the domain layer, which holds pure types and rules and performs no I/O.
This keeps the behaviour of `ProjectFiles` explicit for every caller in the deps module.

Business Rules: `ProjectFiles` keeps the deps module rules in one place so every caller applies them
the same way. `ProjectFiles` gives the same answer for the same inputs as long as the files, stores
or processes behind it are unchanged. This keeps the behaviour of `ProjectFiles` explicit for every
caller in the deps module. The deps module resolves lockfile-exact dependency versions and serves
their documentation from local package caches without network access.

Contract Guarantees:
- `ProjectFiles` never returns a value that breaks the invariants of its own type
- `ProjectFiles` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `ProjectFiles` keeps the deps module rules in one place so every caller applies them the same way
- `ProjectFiles` gives the same answer for the same inputs as long as the files, stores or processes
  behind it are unchanged

Usage Context:
- called by the deps application services when a request needs project files
- not referenced directly by any test

Methods:
- `read_text` - read text
- `ProjectFiles` applies the same rule on every call, independent of call order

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
pub trait ProjectFiles {
    /*
    Description: The text of a repository-relative file, `None` when it does not exist. It belongs
    to the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the domain layer,
    which holds pure types and rules and performs no I/O.

    Algorithm: `ProjectFiles::read_text` is a port method whose adapter reads a file under the
    project root, so its result depends on that external state as well as on its arguments.

    Business Rules Applied: `ProjectFiles::read_text` keeps the deps module rules in one place so
    every caller applies them the same way. `ProjectFiles::read_text` gives the same answer for the
    same inputs as long as the external state it reads is unchanged.

    Validation Steps: `ProjectFiles::read_text` performs no runtime validation of its own; the types
    of its inputs already carry every invariant it needs, so invalid values cannot reach it. This
    keeps the behaviour of `ProjectFiles::read_text` explicit for every caller in the deps module.

    Side Effects: `ProjectFiles::read_text` is a port method whose adapter reads a file under the
    project root.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `ProjectFiles::read_text` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `ProjectFiles::read_text` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `ProjectFiles::read_text` is dominated by I/O: it is a port method
    whose adapter reads a file under the project root.

    Thread Safety: `ProjectFiles::read_text` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `ProjectFiles::read_text` keeps the deps module rules in one place so every
    caller applies them the same way. `ProjectFiles::read_text` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Domain Standards: `ProjectFiles::read_text` keeps the deps module rules in one place so every
    caller applies them the same way. `ProjectFiles::read_text` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call;
      `ProjectFiles::read_text` reads it without keeping a copy after the call returns

    Returns: `Result<Option<String>, EngineError>`, carrying `Option<String>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `ProjectFiles::read_text` ends.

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
    fn read_text(&self, path: &str) -> Result<Option<String>, EngineError>;
}
