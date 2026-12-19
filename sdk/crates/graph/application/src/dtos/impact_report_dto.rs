use shared_api_domain::Json;

/*
Purpose: A symbol touched by the diff or reached through reverse call edges. It belongs to the graph
module, which turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports. It sits in the application layer, which orchestrates
domain rules and ports into use cases without touching storage directly. This keeps the behaviour of
`ImpactSymbol` explicit for every caller in the graph module. The graph module turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

Fields Overview: `path` - the path, stored as `String`. `name` - the name, stored as `String`.
`kind` - the kind, stored as `String`. `start_line` - the start line, stored as `u32`. `end_line` -
the end line, stored as `u32`. `distance` - the distance, stored as `usize`.

Domain Model Differences:
- `ImpactSymbol` keeps the graph module rules in one place so every caller applies them the same way
- `ImpactSymbol` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Serialization Support: `ImpactSymbol` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Validation Rules: None. `ImpactSymbol` performs no validation of its own.

Usage Context:
- called by the graph presentation layer when a request needs impact symbol
- used in tests to exercise impact symbol without the full engine

API Stability: `ImpactSymbol` is public API of the graph application crate; changing its signature
is a breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `ImpactSymbol`; the type signature
remains the source of truth for its shape.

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
pub struct ImpactSymbol {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub start_line: u32,
    pub end_line: u32,
    /// 0 for changed symbols, otherwise the number of call hops to a changed symbol.
    pub distance: usize,
}

/*
Purpose: A test selected to run for the change. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the application layer, which orchestrates domain rules and ports into use
cases without touching storage directly. This keeps the behaviour of `AffectedTest` explicit for
every caller in the graph module. The graph module turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports.

Fields Overview: `path` - the path, stored as `String`. `name` - the name, stored as `String`.
`line` - the line, stored as `u32`. `language` - the language, stored as `String`. `reason` - the
reason, stored as `String`. `run_hint` - the run hint, stored as `String`.

Domain Model Differences:
- `AffectedTest` keeps the graph module rules in one place so every caller applies them the same way
- `AffectedTest` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Serialization Support: `AffectedTest` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Validation Rules: None. `AffectedTest` performs no validation of its own.

Usage Context:
- called by the graph presentation layer when a request needs affected test
- used in tests to exercise affected test without the full engine

API Stability: `AffectedTest` is public API of the graph application crate; changing its signature
is a breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `AffectedTest`; the type signature
remains the source of truth for its shape.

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
pub struct AffectedTest {
    pub path: String,
    pub name: String,
    pub line: u32,
    pub language: String,
    pub reason: String,
    pub run_hint: String,
}

/*
Purpose: `ImpactReport` is the impact report type of the graph application layer. It belongs to the
graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly. This keeps the
behaviour of `ImpactReport` explicit for every caller in the graph module. The graph module turns
indexed definitions and references into a weighted symbol graph that powers the ranked repo map and
change impact reports.

Fields Overview: `diff` - the diff, stored as `String`. `changed_files` - the changed files, stored
as `Vec<String>`. `changed_symbols` - the changed symbols, stored as `Vec<ImpactSymbol>`.
`impacted_symbols` - the impacted symbols, stored as `Vec<ImpactSymbol>`. `impacted_files` - the
impacted files, stored as `Vec<String>`. `affected_tests` - the affected tests, stored as
`Vec<AffectedTest>`.

Domain Model Differences:
- `ImpactReport` keeps the graph module rules in one place so every caller applies them the same way
- `ImpactReport` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Serialization Support: `ImpactReport` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Validation Rules: None. `ImpactReport` performs no validation of its own.

Usage Context:
- called by the graph presentation layer when a request needs impact report
- used in tests to exercise impact report without the full engine

API Stability: `ImpactReport` is public API of the graph application crate; changing its signature
is a breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `ImpactReport`; the type signature
remains the source of truth for its shape.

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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImpactReport {
    pub diff: String,
    pub changed_files: Vec<String>,
    pub changed_symbols: Vec<ImpactSymbol>,
    pub impacted_symbols: Vec<ImpactSymbol>,
    pub impacted_files: Vec<String>,
    pub affected_tests: Vec<AffectedTest>,
}

/*
Purpose: The function `symbols_json` computes the symbols json result from its arguments. It belongs
to the graph module, which turns indexed definitions and references into a weighted symbol graph
that powers the ranked repo map and change impact reports. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Parameters:
- `items` - the items of type `&[ImpactSymbol]`, borrowed for the duration of the call

Transformation Logic: `symbols_json` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`symbols_json` explicit for every caller in the graph module.

Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it after
`symbols_json` ends. No partially built value is ever returned.

Error Handling: `symbols_json` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `symbols_json`
explicit for every caller in the graph module.

Side Effects: None. `symbols_json` is pure.

Thread Safety: `symbols_json` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the graph presentation layer when a request needs symbols json
- used in tests to exercise symbols json without the full engine

Panics: None. `symbols_json` does not panic.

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
fn symbols_json(items: &[ImpactSymbol]) -> Json {
    Json::arr(items.iter().map(|s| {
        Json::obj([
            ("path", Json::from(&s.path)),
            ("name", Json::from(&s.name)),
            ("kind", Json::from(&s.kind)),
            ("start_line", Json::from(s.start_line)),
            ("end_line", Json::from(s.end_line)),
            ("distance", Json::from(s.distance)),
        ])
    }))
}

impl ImpactReport {
    /*
    Purpose: The method `ImpactReport::to_json` converts the value json. It belongs to the graph
    module, which turns indexed definitions and references into a weighted symbol graph that powers
    the ranked repo map and change impact reports. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters: None. `ImpactReport::to_json` takes no arguments besides the `&self` receiver.

    Input Validation: None. `ImpactReport::to_json` performs no validation of its own.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `ImpactReport::to_json` ends. No partially built value is ever returned.

    Side Effects: None. `ImpactReport::to_json` is pure.

    Error Handling: `ImpactReport::to_json` has no failure path that returns an error; inputs that
    cannot be handled fall back to a well-defined default value.

    Thread Safety: `ImpactReport::to_json` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `ImpactReport::to_json` needs no live service to test; tests build its inputs
    in memory and compare the result directly.

    Usage Context:
    - called by the graph presentation layer when a request needs to json
    - used in tests to exercise to json without the full engine

    Visibility: `ImpactReport::to_json` is public API of the graph application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `ImpactReport::to_json` does not panic.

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
            ("diff", Json::from(&self.diff)),
            ("changed_files", Json::from(self.changed_files.clone())),
            ("changed_symbols", symbols_json(&self.changed_symbols)),
            ("impacted_symbols", symbols_json(&self.impacted_symbols)),
            ("impacted_files", Json::from(self.impacted_files.clone())),
            (
                "affected_tests",
                Json::arr(self.affected_tests.iter().map(|t| {
                    Json::obj([
                        ("path", Json::from(&t.path)),
                        ("name", Json::from(&t.name)),
                        ("line", Json::from(t.line)),
                        ("language", Json::from(&t.language)),
                        ("reason", Json::from(&t.reason)),
                        ("run_hint", Json::from(&t.run_hint)),
                    ])
                })),
            ),
        ])
    }
}
