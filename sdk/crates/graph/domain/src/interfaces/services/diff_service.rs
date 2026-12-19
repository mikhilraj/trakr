use shared_api_domain::EngineError;

use crate::models::value_objects::diff_spec::DiffSpec;
use crate::models::value_objects::file_change::FileChange;

/*
Description: Produces the changed files and line ranges of a diff. It belongs to the graph module,
which turns indexed definitions and references into a weighted symbol graph that powers the ranked
repo map and change impact reports. It sits in the domain layer, which holds pure types and rules
and performs no I/O.

Business Rules: `DiffSource` keeps the graph module rules in one place so every caller applies them
the same way. `DiffSource` gives the same answer for the same inputs as long as the files, stores or
processes behind it are unchanged. This keeps the behaviour of `DiffSource` explicit for every
caller in the graph module. The graph module turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports.

Contract Guarantees:
- `DiffSource` never returns a value that breaks the invariants of its own type
- `DiffSource` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `DiffSource` keeps the graph module rules in one place so every caller applies them the same way
- `DiffSource` gives the same answer for the same inputs as long as the files, stores or processes
  behind it are unchanged

Usage Context:
- called by the graph application services when a request needs diff source
- used in tests to exercise diff source without the full engine

Methods:
- `changes` - changes
- `DiffSource` applies the same rule on every call, independent of call order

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
pub trait DiffSource {
    /*
    Description: The method `DiffSource::changes` computes the changes result from its arguments. It
    belongs to the graph module, which turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports. It sits in the domain
    layer, which holds pure types and rules and performs no I/O.

    Algorithm: `DiffSource::changes` is a port method whose adapter runs the `git` executable as a
    child process, so its result depends on that external state as well as on its arguments.

    Business Rules Applied: `DiffSource::changes` keeps the graph module rules in one place so every
    caller applies them the same way. `DiffSource::changes` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Validation Steps: `DiffSource::changes` performs no runtime validation of its own; the types of
    its inputs already carry every invariant it needs, so invalid values cannot reach it. This keeps
    the behaviour of `DiffSource::changes` explicit for every caller in the graph module.

    Side Effects: `DiffSource::changes` is a port method whose adapter runs the `git` executable as
    a child process.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `DiffSource::changes` are well-typed values; after
    a successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Post-conditions: Before the call the inputs of `DiffSource::changes` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `DiffSource::changes` is dominated by I/O: it is a port method whose
    adapter runs the `git` executable as a child process.

    Thread Safety: `DiffSource::changes` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `DiffSource::changes` keeps the graph module rules in one place so every caller
    applies them the same way. `DiffSource::changes` gives the same answer for the same inputs as
    long as the external state it reads is unchanged.

    Domain Standards: `DiffSource::changes` keeps the graph module rules in one place so every
    caller applies them the same way. `DiffSource::changes` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Parameters:
    - `spec` - the spec of type `&DiffSpec`, borrowed for the duration of the call;
      `DiffSource::changes` reads it without keeping a copy after the call returns

    Returns: `Result<Vec<FileChange>, EngineError>`, carrying `Vec<FileChange>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `DiffSource::changes` ends.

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
    fn changes(&self, spec: &DiffSpec) -> Result<Vec<FileChange>, EngineError>;
}
