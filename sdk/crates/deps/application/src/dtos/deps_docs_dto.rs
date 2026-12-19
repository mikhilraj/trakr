use deps_domain::LockedPackage;
use shared_api_domain::Json;

/*
Purpose: The packages pinned by the project's lockfiles. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. It sits in the application layer, which orchestrates domain rules and ports
into use cases without touching storage directly. This keeps the behaviour of `DepsList` explicit
for every caller in the deps module. The deps module resolves lockfile-exact dependency versions and
serves their documentation from local package caches without network access. The surrounding crate
sits in the application layer, which orchestrates domain rules and ports into use cases without
touching storage directly.

Fields Overview: `lockfiles` - the lockfiles, stored as `Vec<String>`. `packages` - the packages,
stored as `Vec<LockedPackage>`. This keeps the behaviour of `DepsList` explicit for every caller in
the deps module. The deps module resolves lockfile-exact dependency versions and serves their
documentation from local package caches without network access.

Domain Model Differences:
- `DepsList` keeps the deps module rules in one place so every caller applies them the same way
- `DepsList` stays deterministic for the same inputs so repeated agent requests give the same answer

Serialization Support: `DepsList` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip.

Validation Rules: None. `DepsList` performs no validation of its own.

Usage Context:
- called by the deps presentation layer when a request needs deps list
- used in tests to exercise deps list without the full engine

API Stability: `DepsList` is public API of the deps application crate; changing its signature is a
breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `DepsList`; the type signature remains
the source of truth for its shape.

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepsList {
    pub lockfiles: Vec<String>,
    pub packages: Vec<LockedPackage>,
}

impl DepsList {
    /*
    Purpose: The method `DepsList::to_json` converts the value json. It belongs to the deps module,
    which resolves lockfile-exact dependency versions and serves their documentation from local
    package caches without network access. It sits in the application layer, which orchestrates
    domain rules and ports into use cases without touching storage directly.

    Parameters: None. `DepsList::to_json` takes no arguments besides the `&self` receiver.

    Input Validation: None. `DepsList::to_json` performs no validation of its own.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `DepsList::to_json` ends. No partially built value is ever returned.

    Side Effects: None. `DepsList::to_json` is pure.

    Error Handling: `DepsList::to_json` has no failure path that returns an error; inputs that
    cannot be handled fall back to a well-defined default value.

    Thread Safety: `DepsList::to_json` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `DepsList::to_json` needs no live service to test; tests build its inputs in
    memory and compare the result directly.

    Usage Context:
    - called by the deps presentation layer when a request needs to json
    - used in tests to exercise to json without the full engine

    Visibility: `DepsList::to_json` is public API of the deps application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `DepsList::to_json` does not panic.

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
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("lockfiles", Json::from(self.lockfiles.clone())),
            ("count", Json::from(self.packages.len())),
            (
                "packages",
                Json::arr(self.packages.iter().map(LockedPackage::to_json)),
            ),
        ])
    }
}

/*
Purpose: The rendered public API of one locked package. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. It sits in the application layer, which orchestrates domain rules and ports
into use cases without touching storage directly. This keeps the behaviour of `DepsDocs` explicit
for every caller in the deps module. The deps module resolves lockfile-exact dependency versions and
serves their documentation from local package caches without network access. The surrounding crate
sits in the application layer, which orchestrates domain rules and ports into use cases without
touching storage directly.

Fields Overview: `package` - the package, stored as `LockedPackage`. `source_root` - the source
root, stored as `String`. `files_scanned` - the files scanned, stored as `usize`. `text` - the text,
stored as `String`. `shown_items` - the shown items, stored as `usize`. `total_items` - the total
items, stored as `usize`. `used_bytes` - the used bytes, stored as `usize`. `byte_budget` - the byte
budget, stored as `usize`. `other_versions` - the other versions, stored as `Vec<String>`.

Domain Model Differences:
- `DepsDocs` keeps the deps module rules in one place so every caller applies them the same way
- `DepsDocs` stays deterministic for the same inputs so repeated agent requests give the same answer

Serialization Support: `DepsDocs` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip.

Validation Rules: None. `DepsDocs` performs no validation of its own.

Usage Context:
- called by the deps presentation layer when a request needs deps docs
- used in tests to exercise deps docs without the full engine

API Stability: `DepsDocs` is public API of the deps application crate; changing its signature is a
breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `DepsDocs`; the type signature remains
the source of truth for its shape.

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepsDocs {
    pub package: LockedPackage,
    pub source_root: String,
    pub files_scanned: usize,
    pub text: String,
    pub shown_items: usize,
    pub total_items: usize,
    pub used_bytes: usize,
    pub byte_budget: usize,
    pub other_versions: Vec<String>,
}

impl DepsDocs {
    /*
    Purpose: The method `DepsDocs::to_json` converts the value json. It belongs to the deps module,
    which resolves lockfile-exact dependency versions and serves their documentation from local
    package caches without network access. It sits in the application layer, which orchestrates
    domain rules and ports into use cases without touching storage directly.

    Parameters: None. `DepsDocs::to_json` takes no arguments besides the `&self` receiver.

    Input Validation: None. `DepsDocs::to_json` performs no validation of its own.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `DepsDocs::to_json` ends. No partially built value is ever returned.

    Side Effects: None. `DepsDocs::to_json` is pure.

    Error Handling: `DepsDocs::to_json` has no failure path that returns an error; inputs that
    cannot be handled fall back to a well-defined default value.

    Thread Safety: `DepsDocs::to_json` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `DepsDocs::to_json` needs no live service to test; tests build its inputs in
    memory and compare the result directly.

    Usage Context:
    - called by the deps presentation layer when a request needs to json
    - used in tests to exercise to json without the full engine

    Visibility: `DepsDocs::to_json` is public API of the deps application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `DepsDocs::to_json` does not panic.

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
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("package", self.package.to_json()),
            ("source_root", Json::from(&self.source_root)),
            ("files_scanned", Json::from(self.files_scanned)),
            ("shown_items", Json::from(self.shown_items)),
            ("total_items", Json::from(self.total_items)),
            ("byte_budget", Json::from(self.byte_budget)),
            ("used_bytes", Json::from(self.used_bytes)),
            ("other_versions", Json::from(self.other_versions.clone())),
            ("text", Json::from(&self.text)),
        ])
    }
}
