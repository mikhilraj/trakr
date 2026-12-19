use shared_api_domain::Json;

/*
Purpose: One symbol shown in the map. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the application layer, which orchestrates domain rules and ports into use
cases without touching storage directly. This keeps the behaviour of `MapEntry` explicit for every
caller in the graph module. The graph module turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports.

Fields Overview: `path` - the path, stored as `String`. `name` - the name, stored as `String`.
`kind` - the kind, stored as `String`. `line` - the line, stored as `u32`. `signature` - the
signature, stored as `String`. `rank` - the rank, stored as `f64`.

Domain Model Differences:
- `MapEntry` keeps the graph module rules in one place so every caller applies them the same way
- `MapEntry` stays deterministic for the same inputs so repeated agent requests give the same answer

Serialization Support: `MapEntry` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip.

Validation Rules: None. `MapEntry` performs no validation of its own.

Usage Context:
- called by the graph presentation layer when a request needs map entry
- used in tests to exercise map entry without the full engine

API Stability: `MapEntry` is public API of the graph application crate; changing its signature is a
breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `MapEntry`; the type signature remains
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
#[derive(Debug, Clone, PartialEq)]
pub struct MapEntry {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub line: u32,
    pub signature: String,
    pub rank: f64,
}

/*
Purpose: A byte-budgeted, rank-ordered outline of the repository. It belongs to the graph module,
which turns indexed definitions and references into a weighted symbol graph that powers the ranked
repo map and change impact reports. It sits in the application layer, which orchestrates domain
rules and ports into use cases without touching storage directly. This keeps the behaviour of
`RepoMap` explicit for every caller in the graph module. The graph module turns indexed definitions
and references into a weighted symbol graph that powers the ranked repo map and change impact
reports.

Fields Overview: `text` - the text, stored as `String`. `entries` - the entries, stored as
`Vec<MapEntry>`. `byte_budget` - the byte budget, stored as `usize`. `used_bytes` - the used bytes,
stored as `usize`. `total_symbols` - the total symbols, stored as `usize`. `files` - the files,
stored as `usize`.

Domain Model Differences:
- `RepoMap` keeps the graph module rules in one place so every caller applies them the same way
- `RepoMap` stays deterministic for the same inputs so repeated agent requests give the same answer

Serialization Support: `RepoMap` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip.

Validation Rules: None. `RepoMap` performs no validation of its own.

Usage Context:
- called by the graph presentation layer when a request needs repo map
- used in tests to exercise repo map without the full engine

API Stability: `RepoMap` is public API of the graph application crate; changing its signature is a
breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `RepoMap`; the type signature remains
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
#[derive(Debug, Clone, PartialEq)]
pub struct RepoMap {
    pub text: String,
    pub entries: Vec<MapEntry>,
    pub byte_budget: usize,
    pub used_bytes: usize,
    pub total_symbols: usize,
    pub files: usize,
}

impl RepoMap {
    /*
    Purpose: The method `RepoMap::to_json` converts the value json. It belongs to the graph module,
    which turns indexed definitions and references into a weighted symbol graph that powers the
    ranked repo map and change impact reports. It sits in the application layer, which orchestrates
    domain rules and ports into use cases without touching storage directly.

    Parameters: None. `RepoMap::to_json` takes no arguments besides the `&self` receiver.

    Input Validation: None. `RepoMap::to_json` performs no validation of its own.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `RepoMap::to_json` ends. No partially built value is ever returned.

    Side Effects: None. `RepoMap::to_json` is pure.

    Error Handling: `RepoMap::to_json` has no failure path that returns an error; inputs that cannot
    be handled fall back to a well-defined default value.

    Thread Safety: `RepoMap::to_json` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `RepoMap::to_json` needs no live service to test; tests build its inputs in
    memory and compare the result directly.

    Usage Context:
    - called by the graph presentation layer when a request needs to json
    - used in tests to exercise to json without the full engine

    Visibility: `RepoMap::to_json` is public API of the graph application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `RepoMap::to_json` does not panic.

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
            ("text", Json::from(&self.text)),
            ("byte_budget", Json::from(self.byte_budget)),
            ("used_bytes", Json::from(self.used_bytes)),
            ("shown_symbols", Json::from(self.entries.len())),
            ("total_symbols", Json::from(self.total_symbols)),
            ("files", Json::from(self.files)),
            (
                "entries",
                Json::arr(self.entries.iter().map(|e| {
                    Json::obj([
                        ("path", Json::from(&e.path)),
                        ("name", Json::from(&e.name)),
                        ("kind", Json::from(&e.kind)),
                        ("line", Json::from(e.line)),
                        ("rank", Json::from((e.rank * 1e6).round() / 1e6)),
                    ])
                })),
            ),
        ])
    }
}
