use shared_api_domain::{EngineError, Language};

use crate::models::value_objects::fold_region::FoldRegion;

/*
Description: Locates the definitions of a file (from its syntax tree). It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O. This keeps the behaviour of `FoldRegionSource` explicit for every caller in the folder module.

Business Rules: `FoldRegionSource` keeps the folder module rules in one place so every caller
applies them the same way. `FoldRegionSource` stays deterministic for the same inputs so repeated
agent requests give the same answer. This keeps the behaviour of `FoldRegionSource` explicit for
every caller in the folder module. The folder module folds source files into token-budgeted outlines
that an agent can expand back to the exact original text.

Contract Guarantees:
- `FoldRegionSource` never returns a value that breaks the invariants of its own type
- `FoldRegionSource` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `FoldRegionSource` keeps the folder module rules in one place so every caller applies them the
  same way
- `FoldRegionSource` stays deterministic for the same inputs so repeated agent requests give the
  same answer

Usage Context:
- called by the folder application services when a request needs fold region source
- used in tests to exercise fold region source without the full engine

Methods:
- `regions` - regions
- `FoldRegionSource` applies the same rule on every call, independent of call order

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
pub trait FoldRegionSource {
    /*
    Description: The method `FoldRegionSource::regions` computes the regions result from its
    arguments. It belongs to the folder module, which folds source files into token-budgeted
    outlines that an agent can expand back to the exact original text. It sits in the domain layer,
    which holds pure types and rules and performs no I/O.

    Algorithm: `FoldRegionSource::regions` reads its inputs, applies the folder rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied: `FoldRegionSource::regions` keeps the folder module rules in one place
    so every caller applies them the same way. `FoldRegionSource::regions` stays deterministic for
    the same inputs so repeated agent requests give the same answer.

    Validation Steps: `FoldRegionSource::regions` performs no runtime validation of its own; the
    types of its inputs already carry every invariant it needs, so invalid values cannot reach it.
    This keeps the behaviour of `FoldRegionSource::regions` explicit for every caller in the folder
    module.

    Side Effects: None. `FoldRegionSource::regions` is pure.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `FoldRegionSource::regions` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `FoldRegionSource::regions` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FoldRegionSource::regions` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `FoldRegionSource::regions` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `FoldRegionSource::regions` keeps the folder module rules in one place so every
    caller applies them the same way. `FoldRegionSource::regions` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Domain Standards: `FoldRegionSource::regions` keeps the folder module rules in one place so
    every caller applies them the same way. `FoldRegionSource::regions` stays deterministic for the
    same inputs so repeated agent requests give the same answer.

    Parameters:
    - `language` - the language of type `Language`, taken by value
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `source` - the source of type `&[u8]`, borrowed for the duration of the call

    Returns: `Result<Vec<FoldRegion>, EngineError>`, carrying `Vec<FoldRegion>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `FoldRegionSource::regions` ends.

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
    fn regions(
        &self,
        language: Language,
        path: &str,
        source: &[u8],
    ) -> Result<Vec<FoldRegion>, EngineError>;
}
