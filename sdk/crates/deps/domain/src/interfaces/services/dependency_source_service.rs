use shared_api_domain::EngineError;

use crate::models::value_objects::locked_package::LockedPackage;
use crate::models::value_objects::package_source::PackageSource;

/*
Description: Finds the local source of a locked package without any network access. It belongs to
the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the domain layer, which holds pure
types and rules and performs no I/O. This keeps the behaviour of `DependencySources` explicit for
every caller in the deps module.

Business Rules: `DependencySources` keeps the deps module rules in one place so every caller applies
them the same way. `DependencySources` stays deterministic for the same inputs so repeated agent
requests give the same answer. This keeps the behaviour of `DependencySources` explicit for every
caller in the deps module. The deps module resolves lockfile-exact dependency versions and serves
their documentation from local package caches without network access.

Contract Guarantees:
- `DependencySources` never returns a value that breaks the invariants of its own type
- `DependencySources` leaves its inputs unchanged when it refuses a request

Implementation Responsibilities:
- `DependencySources` keeps the deps module rules in one place so every caller applies them the same
  way
- `DependencySources` stays deterministic for the same inputs so repeated agent requests give the
  same answer

Usage Context:
- called by the deps application services when a request needs dependency sources
- used in tests to exercise dependency sources without the full engine

Methods:
- `locate` - locate
- `DependencySources` applies the same rule on every call, independent of call order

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
pub trait DependencySources {
    /*
    Description: `DEPENDENCY_SOURCE_MISSING` names every location searched when nothing is found. It
    belongs to the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the domain layer,
    which holds pure types and rules and performs no I/O.

    Algorithm: `DependencySources::locate` reads its inputs, applies the deps rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied: `DependencySources::locate` keeps the deps module rules in one place so
    every caller applies them the same way. `DependencySources::locate` stays deterministic for the
    same inputs so repeated agent requests give the same answer.

    Validation Steps: `DependencySources::locate` performs no runtime validation of its own; the
    types of its inputs already carry every invariant it needs, so invalid values cannot reach it.
    This keeps the behaviour of `DependencySources::locate` explicit for every caller in the deps
    module.

    Side Effects: None. `DependencySources::locate` is pure.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre-conditions: Before the call the inputs of `DependencySources::locate` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Post-conditions: Before the call the inputs of `DependencySources::locate` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `DependencySources::locate` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `DependencySources::locate` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `DependencySources::locate` keeps the deps module rules in one place so every
    caller applies them the same way. `DependencySources::locate` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Domain Standards: `DependencySources::locate` keeps the deps module rules in one place so every
    caller applies them the same way. `DependencySources::locate` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters:
    - `package` - the package of type `&LockedPackage`, borrowed for the duration of the call;
      `DependencySources::locate` reads it without keeping a copy after the call returns

    Returns: `Result<PackageSource, EngineError>`, carrying `PackageSource` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `DependencySources::locate` ends.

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
    fn locate(&self, package: &LockedPackage) -> Result<PackageSource, EngineError>;
}
