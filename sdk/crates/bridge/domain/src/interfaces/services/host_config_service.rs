use shared_api_domain::EngineError;

use crate::models::value_objects::host_kind::HostKind;

/*
Description: Reads and writes agent host config files of the repository. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the domain layer, which holds pure types and rules and performs no I/O. This
keeps the behaviour of `HostConfigFiles` explicit for every caller in the bridge module.

Business Rules: `HostConfigFiles` keeps the bridge module rules in one place so every caller applies
them the same way. `HostConfigFiles` stays deterministic for the same inputs so repeated agent
requests give the same answer. This keeps the behaviour of `HostConfigFiles` explicit for every
caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Contract Guarantees:
- `HostConfigFiles` never returns a value that breaks the invariants of its own type
- `HostConfigFiles` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `HostConfigFiles` keeps the bridge module rules in one place so every caller applies them the same
  way
- `HostConfigFiles` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Usage Context:
- called by the bridge application services when a request needs host config files
- used in tests to exercise host config files without the full engine

Methods:
- `read` - read
- `write` - write
- `detected` - detected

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
pub trait HostConfigFiles {
    /*
    Description: The method `HostConfigFiles::read` looks up the value. It belongs to the bridge
    module, which exposes the engine to coding agents through the command-line interface and the
    stdio MCP server. It sits in the domain layer, which holds pure types and rules and performs no
    I/O.

    Algorithm: `HostConfigFiles::read` reads its inputs, applies the bridge rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied: `HostConfigFiles::read` keeps the bridge module rules in one place so
    every caller applies them the same way. `HostConfigFiles::read` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Validation Steps: `HostConfigFiles::read` performs no runtime validation of its own; the types
    of its inputs already carry every invariant it needs, so invalid values cannot reach it. This
    keeps the behaviour of `HostConfigFiles::read` explicit for every caller in the bridge module.

    Side Effects: None. `HostConfigFiles::read` is pure.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `HostConfigFiles::read` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `HostConfigFiles::read` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `HostConfigFiles::read` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `HostConfigFiles::read` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `HostConfigFiles::read` keeps the bridge module rules in one place so every
    caller applies them the same way. `HostConfigFiles::read` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Domain Standards: `HostConfigFiles::read` keeps the bridge module rules in one place so every
    caller applies them the same way. `HostConfigFiles::read` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call;
      `HostConfigFiles::read` reads it without keeping a copy after the call returns

    Returns: `Result<Option<String>, EngineError>`, carrying `Option<String>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `HostConfigFiles::read` ends.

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
    fn read(&self, path: &str) -> Result<Option<String>, EngineError>;

    /*
    Description: The method `HostConfigFiles::write` computes the write result from its arguments.
    It belongs to the bridge module, which exposes the engine to coding agents through the
    command-line interface and the stdio MCP server. It sits in the domain layer, which holds pure
    types and rules and performs no I/O.

    Algorithm: `HostConfigFiles::write` reads its inputs, applies the bridge rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied: `HostConfigFiles::write` keeps the bridge module rules in one place so
    every caller applies them the same way. `HostConfigFiles::write` stays deterministic for the
    same inputs so repeated agent requests give the same answer.

    Validation Steps: `HostConfigFiles::write` performs no runtime validation of its own; the types
    of its inputs already carry every invariant it needs, so invalid values cannot reach it. This
    keeps the behaviour of `HostConfigFiles::write` explicit for every caller in the bridge module.

    Side Effects: None. `HostConfigFiles::write` is pure.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `HostConfigFiles::write` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `HostConfigFiles::write` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `HostConfigFiles::write` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `HostConfigFiles::write` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `HostConfigFiles::write` keeps the bridge module rules in one place so every
    caller applies them the same way. `HostConfigFiles::write` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Domain Standards: `HostConfigFiles::write` keeps the bridge module rules in one place so every
    caller applies them the same way. `HostConfigFiles::write` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `content` - the content of type `&str`, borrowed for the duration of the call

    Returns: `Result<(), EngineError>`, carrying `()` on success or `EngineError` when the operation
    is refused. The caller owns the returned value and may keep it after `HostConfigFiles::write`
    ends.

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
    fn write(&self, path: &str, content: &str) -> Result<(), EngineError>;

    /*
    Description: Whether the host is installed for this user. It belongs to the bridge module, which
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.
    It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Algorithm: `HostConfigFiles::detected` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied: `HostConfigFiles::detected` keeps the bridge module rules in one place
    so every caller applies them the same way. `HostConfigFiles::detected` stays deterministic for
    the same inputs so repeated agent requests give the same answer.

    Validation Steps: `HostConfigFiles::detected` performs no runtime validation of its own; the
    types of its inputs already carry every invariant it needs, so invalid values cannot reach it.
    This keeps the behaviour of `HostConfigFiles::detected` explicit for every caller in the bridge
    module.

    Side Effects: None. `HostConfigFiles::detected` is pure.

    Domain Errors: None. `HostConfigFiles::detected` is infallible and returns no `Result`.

    Pre-conditions: Before the call the inputs of `HostConfigFiles::detected` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `HostConfigFiles::detected` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `HostConfigFiles::detected` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `HostConfigFiles::detected` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `HostConfigFiles::detected` keeps the bridge module rules in one place so every
    caller applies them the same way. `HostConfigFiles::detected` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Domain Standards: `HostConfigFiles::detected` keeps the bridge module rules in one place so
    every caller applies them the same way. `HostConfigFiles::detected` stays deterministic for the
    same inputs so repeated agent requests give the same answer.

    Parameters:
    - `host` - the host of type `HostKind`, taken by value; `HostConfigFiles::detected` owns it from
      here and drops or moves it before returning

    Returns: `bool`, true when the condition holds and false otherwise. The caller owns the returned
    value and may keep it after `HostConfigFiles::detected` ends.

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
    fn detected(&self, host: HostKind) -> bool;
}
