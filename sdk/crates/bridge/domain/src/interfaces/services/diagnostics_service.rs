use crate::models::value_objects::diagnostic_check::DiagnosticCheck;

/*
Description: Environment checks behind `doctor`. It belongs to the bridge module, which exposes the
engine to coding agents through the command-line interface and the stdio MCP server. It sits in the
domain layer, which holds pure types and rules and performs no I/O. This keeps the behaviour of
`Diagnostics` explicit for every caller in the bridge module.

Business Rules: `Diagnostics` keeps the bridge module rules in one place so every caller applies
them the same way. `Diagnostics` stays deterministic for the same inputs so repeated agent requests
give the same answer. This keeps the behaviour of `Diagnostics` explicit for every caller in the
bridge module. The bridge module exposes the engine to coding agents through the command-line
interface and the stdio MCP server.

Contract Guarantees:
- `Diagnostics` never returns a value that breaks the invariants of its own type
- `Diagnostics` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `Diagnostics` keeps the bridge module rules in one place so every caller applies them the same way
- `Diagnostics` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Usage Context:
- called by the bridge application services when a request needs diagnostics
- used in tests to exercise diagnostics without the full engine

Methods:
- `run` - run
- `Diagnostics` applies the same rule on every call, independent of call order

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
pub trait Diagnostics {
    /*
    Description: The method `Diagnostics::run` runs the operation. It belongs to the bridge module,
    which exposes the engine to coding agents through the command-line interface and the stdio MCP
    server. It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Algorithm: `Diagnostics::run` reads its inputs, applies the bridge rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied: `Diagnostics::run` keeps the bridge module rules in one place so every
    caller applies them the same way. `Diagnostics::run` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Validation Steps: `Diagnostics::run` performs no runtime validation of its own; the types of its
    inputs already carry every invariant it needs, so invalid values cannot reach it. This keeps the
    behaviour of `Diagnostics::run` explicit for every caller in the bridge module.

    Side Effects: None. `Diagnostics::run` is pure.

    Domain Errors: None. `Diagnostics::run` is infallible and returns no `Result`.

    Pre-conditions: Before the call the inputs of `Diagnostics::run` are well-typed values; after a
    successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Post-conditions: Before the call the inputs of `Diagnostics::run` are well-typed values; after a
    successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Performance: `Diagnostics::run` runs in constant time apart from the allocation of the value it
    returns.

    Thread Safety: `Diagnostics::run` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `Diagnostics::run` keeps the bridge module rules in one place so every caller
    applies them the same way. `Diagnostics::run` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Domain Standards: `Diagnostics::run` keeps the bridge module rules in one place so every caller
    applies them the same way. `Diagnostics::run` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters: None. `Diagnostics::run` takes no arguments besides the `&self` receiver.

    Returns: `Vec<DiagnosticCheck>`, owned by the caller. The caller owns the returned value and may
    keep it after `Diagnostics::run` ends. No partially built value is ever returned.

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
    fn run(&self) -> Vec<DiagnosticCheck>;
}
