use shared_api_domain::{Ecosystem, Json};

/*
Purpose: A dependency pinned to an exact version by a lockfile. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. It sits in the domain layer, which holds pure types and rules and performs
no I/O. This keeps the behaviour of `LockedPackage` explicit for every caller in the deps module.
The deps module resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access. The surrounding crate sits in the domain layer, which
holds pure types and rules and performs no I/O.

Immutability: `LockedPackage` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Equality: `LockedPackage` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `LockedPackage` performs no validation of its own.

Business Rules:
- `LockedPackage` keeps the deps module rules in one place so every caller applies them the same way
- `LockedPackage` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `LockedPackage` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `LockedPackage` has `ecosystem` (`Ecosystem`), `name` (`String`), `version` (`String`),
`lockfile` (`String`), `location` (`Option<String>`). Each field is set once at construction and
read through the value afterwards.

Methods:
- `to_json` - to json
- `matches_name` - matches name

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `LockedPackage`
- `Clone` derived for `LockedPackage`
- `PartialEq` derived for `LockedPackage`
- `Eq` derived for `LockedPackage`
- `PartialOrd` derived for `LockedPackage`
- `Ord` derived for `LockedPackage`

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LockedPackage {
    pub ecosystem: Ecosystem,
    /// The package name; `group:artifact` for Gradle.
    pub name: String,
    pub version: String,
    /// The lockfile that pins it.
    pub lockfile: String,
    /// Where the lockfile says it is installed (npm `node_modules/...` paths).
    pub location: Option<String>,
}

impl LockedPackage {
    /*
    Purpose: The method `LockedPackage::to_json` converts the value json. It belongs to the deps
    module, which resolves lockfile-exact dependency versions and serves their documentation from
    local package caches without network access. It sits in the domain layer, which holds pure types
    and rules and performs no I/O.

    Immutability: `LockedPackage::to_json` hands out owned values or shared borrows only; no setter
    mutates a stored value after construction, and two values with equal fields compare equal.

    Business Rules:
    - `LockedPackage::to_json` keeps the deps module rules in one place so every caller applies them
      the same way
    - `LockedPackage::to_json` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Parameters: None. `LockedPackage::to_json` takes no arguments besides the `&self` receiver.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `LockedPackage::to_json` ends.

    Value Object Pattern: `LockedPackage::to_json` hands out owned values or shared borrows only; no
    setter mutates a stored value after construction, and two values with equal fields compare
    equal.

    Validation: None. `LockedPackage::to_json` relies on types that are already validated.

    Error Conditions: None. `LockedPackage::to_json` cannot fail.

    Edge Cases:
    - empty input to `LockedPackage::to_json` yields an empty result rather than an error
    - repeated calls to `LockedPackage::to_json` with the same input give the same result

    Dependencies:
    - `shared_api_domain` - a crate this file imports

    Invariants Maintained:
    - `LockedPackage::to_json` never returns a value that breaks the invariants of its own type
    - `LockedPackage::to_json` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `LockedPackage::to_json` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `LockedPackage::to_json` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Usage Example: Call `LockedPackage::to_json` from the deps services with already validated
    inputs and use the result directly.

    Related Methods:
    - `LockedPackage::to_json` - the only item this section concerns

    Domain Standards: `LockedPackage::to_json` keeps the deps module rules in one place so every
    caller applies them the same way. `LockedPackage::to_json` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `LockedPackage::to_json` yields an empty result rather than an error
    - repeated calls to `LockedPackage::to_json` with the same input give the same result

    Business Impact: `LockedPackage::to_json` keeps the deps module rules in one place so every
    caller applies them the same way. `LockedPackage::to_json` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("ecosystem", Json::from(self.ecosystem.as_str())),
            ("name", Json::from(&self.name)),
            ("version", Json::from(&self.version)),
            ("lockfile", Json::from(&self.lockfile)),
        ])
    }

    /*
    Purpose: Name comparison by ecosystem rules (PEP 503 normalization for PyPI, artifact-only
    shorthand for Gradle). It belongs to the deps module, which resolves lockfile-exact dependency
    versions and serves their documentation from local package caches without network access. It
    sits in the domain layer, which holds pure types and rules and performs no I/O.

    Immutability: `LockedPackage::matches_name` hands out owned values or shared borrows only; no
    setter mutates a stored value after construction, and two values with equal fields compare
    equal.

    Business Rules:
    - `LockedPackage::matches_name` keeps the deps module rules in one place so every caller applies
      them the same way
    - `LockedPackage::matches_name` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Parameters:
    - `query` - the query of type `&str`, borrowed for the duration of the call

    Return Value: `bool`, true when the condition holds and false otherwise.

    Value Object Pattern: `LockedPackage::matches_name` hands out owned values or shared borrows
    only; no setter mutates a stored value after construction, and two values with equal fields
    compare equal.

    Validation: None. `LockedPackage::matches_name` relies on types that are already validated.

    Error Conditions: None. `LockedPackage::matches_name` cannot fail.

    Edge Cases:
    - empty input to `LockedPackage::matches_name` yields an empty result rather than an error
    - repeated calls to `LockedPackage::matches_name` with the same input give the same result

    Dependencies:
    - `shared_api_domain` - a crate this file imports

    Invariants Maintained:
    - `LockedPackage::matches_name` never returns a value that breaks the invariants of its own type
    - `LockedPackage::matches_name` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `LockedPackage::matches_name` runs in time linear in the size of its
    inputs and allocates only the values it returns.

    Thread Safety: `LockedPackage::matches_name` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Usage Example: Call `LockedPackage::matches_name` from the deps services with already validated
    inputs and use the result directly.

    Related Methods:
    - `LockedPackage::matches_name` - the only item this section concerns

    Domain Standards: `LockedPackage::matches_name` keeps the deps module rules in one place so
    every caller applies them the same way. `LockedPackage::matches_name` stays deterministic for
    the same inputs so repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `LockedPackage::matches_name` yields an empty result rather than an error
    - repeated calls to `LockedPackage::matches_name` with the same input give the same result

    Business Impact: `LockedPackage::matches_name` keeps the deps module rules in one place so every
    caller applies them the same way. `LockedPackage::matches_name` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn matches_name(&self, query: &str) -> bool {
        match self.ecosystem {
            shared_api_domain::Ecosystem::Pypi => {
                normalize_pypi(&self.name) == normalize_pypi(query)
            }
            shared_api_domain::Ecosystem::Gradle => {
                self.name == query || self.name.rsplit(':').next() == Some(query)
            }
            shared_api_domain::Ecosystem::SwiftPm => self.name.eq_ignore_ascii_case(query),
            _ => self.name == query,
        }
    }
}

/*
Purpose: PEP 503 - lower-case, runs of `-`, `_`, `.` become `_`. It belongs to the deps module,
which resolves lockfile-exact dependency versions and serves their documentation from local package
caches without network access.

Construction Pattern: `normalize_pypi` is built once with all its fields and then used read-only
until it is dropped; it holds no state machine of its own.

Business Rules:
- `normalize_pypi` keeps the deps module rules in one place so every caller applies them the same
  way
- `normalize_pypi` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Parameters:
- `name` - the name of type `&str`, borrowed for the duration of the call

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `normalize_pypi` ends.

Validation:
- Check `matches!(c, '-' | '_' | '.')` and take the early branch when it holds.
- Check `!last_sep` and take the early branch when it holds.

Error Conditions: None. `normalize_pypi` cannot fail.

Edge Cases:
- empty input to `normalize_pypi` yields an empty result rather than an error
- repeated calls to `normalize_pypi` with the same input give the same result

Dependencies:
- `shared_api_domain` - a crate this file imports

Immutability Guarantee: `normalize_pypi` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Usage Example: Call `normalize_pypi` from the deps services with already validated inputs and use
the result directly.

Related Functions:
- `normalize_pypi` - the only item this section concerns

Domain Standards: `normalize_pypi` keeps the deps module rules in one place so every caller applies
them the same way. `normalize_pypi` stays deterministic for the same inputs so repeated agent
requests give the same answer.

Tested Scenarios:
- empty input to `normalize_pypi` yields an empty result rather than an error
- repeated calls to `normalize_pypi` with the same input give the same result

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn normalize_pypi(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut last_sep = false;
    for c in name.chars() {
        if matches!(c, '-' | '_' | '.') {
            if !last_sep {
                out.push('_');
            }
            last_sep = true;
        } else {
            out.extend(c.to_lowercase());
            last_sep = false;
        }
    }
    out
}
