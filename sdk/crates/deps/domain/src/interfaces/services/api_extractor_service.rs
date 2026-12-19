use shared_api_domain::EngineError;

use crate::models::value_objects::api_item::ApiItem;
use crate::models::value_objects::package_source::PackageSource;

/*
Description: Extracts the public API items of a package source. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. It sits in the domain layer, which holds pure types and rules and performs
no I/O. This keeps the behaviour of `ApiExtractor` explicit for every caller in the deps module.

Business Rules: `ApiExtractor` keeps the deps module rules in one place so every caller applies them
the same way. `ApiExtractor` gives the same answer for the same inputs as long as the files, stores
or processes behind it are unchanged. This keeps the behaviour of `ApiExtractor` explicit for every
caller in the deps module. The deps module resolves lockfile-exact dependency versions and serves
their documentation from local package caches without network access.

Contract Guarantees:
- `ApiExtractor` never returns a value that breaks the invariants of its own type
- `ApiExtractor` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `ApiExtractor` keeps the deps module rules in one place so every caller applies them the same way
- `ApiExtractor` gives the same answer for the same inputs as long as the files, stores or processes
  behind it are unchanged

Usage Context:
- called by the deps application services when a request needs api extractor
- not referenced directly by any test

Methods:
- `extract` - extract
- `ApiExtractor` applies the same rule on every call, independent of call order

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
pub trait ApiExtractor {
    /*
    Description: The method `ApiExtractor::extract` computes the extract result from its arguments.
    It belongs to the deps module, which resolves lockfile-exact dependency versions and serves
    their documentation from local package caches without network access. It sits in the domain
    layer, which holds pure types and rules and performs no I/O.

    Algorithm: `ApiExtractor::extract` is a port method whose adapter reads the package's source
    files, so its result depends on that external state as well as on its arguments.

    Business Rules Applied: `ApiExtractor::extract` keeps the deps module rules in one place so
    every caller applies them the same way. `ApiExtractor::extract` gives the same answer for the
    same inputs as long as the external state it reads is unchanged.

    Validation Steps: `ApiExtractor::extract` performs no runtime validation of its own; the types
    of its inputs already carry every invariant it needs, so invalid values cannot reach it. This
    keeps the behaviour of `ApiExtractor::extract` explicit for every caller in the deps module.

    Side Effects: `ApiExtractor::extract` is a port method whose adapter reads the package's source
    files.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `ApiExtractor::extract` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `ApiExtractor::extract` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: The cost of `ApiExtractor::extract` is dominated by I/O: it is a port method whose
    adapter reads the package's source files.

    Thread Safety: `ApiExtractor::extract` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `ApiExtractor::extract` keeps the deps module rules in one place so every
    caller applies them the same way. `ApiExtractor::extract` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Domain Standards: `ApiExtractor::extract` keeps the deps module rules in one place so every
    caller applies them the same way. `ApiExtractor::extract` gives the same answer for the same
    inputs as long as the external state it reads is unchanged.

    Parameters:
    - `source` - the source of type `&PackageSource`, borrowed for the duration of the call;
      `ApiExtractor::extract` reads it without keeping a copy after the call returns

    Returns: `Result<Vec<ApiItem>, EngineError>`, carrying `Vec<ApiItem>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `ApiExtractor::extract` ends.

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
    fn extract(&self, source: &PackageSource) -> Result<Vec<ApiItem>, EngineError>;
}
