use folder_domain::FoldOutcome;
use shared_api_domain::Json;

/*
Purpose: The function `fold_outcome_json` fold outcome json. It belongs to the folder module, which
folds source files into token-budgeted outlines that an agent can expand back to the exact original
text. It sits in the application layer, which orchestrates domain rules and ports into use cases
without touching storage directly.

Parameters:
- `outcome` - the outcome of type `&FoldOutcome`, borrowed for the duration of the call

Transformation Logic: `fold_outcome_json` maps between the in-memory domain values and their stored
or wire form field by field, without losing information on a round trip. This keeps the behaviour of
`fold_outcome_json` explicit for every caller in the folder module.

Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it after
`fold_outcome_json` ends. No partially built value is ever returned.

Error Handling: `fold_outcome_json` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `fold_outcome_json`
explicit for every caller in the folder module.

Side Effects: None. `fold_outcome_json` is pure.

Thread Safety: `fold_outcome_json` is a free function that keeps no global or static mutable state,
so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the folder presentation layer when a request needs fold outcome json
- used in tests to exercise fold outcome json without the full engine

Panics: None. `fold_outcome_json` does not panic.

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
pub fn fold_outcome_json(outcome: &FoldOutcome) -> Json {
    Json::obj([
        ("path", Json::from(&outcome.path)),
        ("text", Json::from(&outcome.text)),
        ("byte_budget", Json::from(outcome.byte_budget)),
        ("original_bytes", Json::from(outcome.original_bytes)),
        ("folded_bytes", Json::from(outcome.folded_bytes)),
        ("saved_bytes", Json::from(outcome.saved_bytes())),
        ("kept", Json::from(outcome.kept.clone())),
        (
            "folds",
            Json::arr(outcome.folds.iter().map(|f| {
                Json::obj([
                    ("id", Json::from(&f.id)),
                    ("name", Json::from(&f.name)),
                    ("start_line", Json::from(f.start_line)),
                    ("end_line", Json::from(f.end_line)),
                    ("lines", Json::from(f.lines())),
                    ("signature", Json::from(&f.signature)),
                ])
            })),
        ),
    ])
}

/*
Purpose: One restored region. It belongs to the folder module, which folds source files into
token-budgeted outlines that an agent can expand back to the exact original text. It sits in the
application layer, which orchestrates domain rules and ports into use cases without touching storage
directly. This keeps the behaviour of `ExpandedRegion` explicit for every caller in the folder
module. The folder module folds source files into token-budgeted outlines that an agent can expand
back to the exact original text. The surrounding crate sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Fields Overview: `id` - the id, stored as `String`. `path` - the path, stored as `String`.
`start_line` - the start line, stored as `u32`. `end_line` - the end line, stored as `u32`.
`original` - the original, stored as `String`.

Domain Model Differences:
- `ExpandedRegion` keeps the folder module rules in one place so every caller applies them the same
  way
- `ExpandedRegion` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Serialization Support: `ExpandedRegion` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Validation Rules: None. `ExpandedRegion` performs no validation of its own.

Usage Context:
- called by the folder presentation layer when a request needs expanded region
- used in tests to exercise expanded region without the full engine

API Stability: `ExpandedRegion` is public API of the folder application crate; changing its
signature is a breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `ExpandedRegion`; the type signature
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
pub struct ExpandedRegion {
    pub id: String,
    pub path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub original: String,
}

/*
Purpose: `ExpandResult` is the expand result type of the folder application layer. It belongs to the
folder module, which folds source files into token-budgeted outlines that an agent can expand back
to the exact original text. It sits in the application layer, which orchestrates domain rules and
ports into use cases without touching storage directly. This keeps the behaviour of `ExpandResult`
explicit for every caller in the folder module. The folder module folds source files into
token-budgeted outlines that an agent can expand back to the exact original text.

Fields Overview: `text` - the text, stored as `Option<String>`. `regions` - the regions, stored as
`Vec<ExpandedRegion>`. This keeps the behaviour of `ExpandResult` explicit for every caller in the
folder module. The folder module folds source files into token-budgeted outlines that an agent can
expand back to the exact original text.

Domain Model Differences:
- `ExpandResult` keeps the folder module rules in one place so every caller applies them the same
  way
- `ExpandResult` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Serialization Support: `ExpandResult` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Validation Rules: None. `ExpandResult` performs no validation of its own.

Usage Context:
- called by the folder presentation layer when a request needs expand result
- used in tests to exercise expand result without the full engine

API Stability: `ExpandResult` is public API of the folder application crate; changing its signature
is a breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `ExpandResult`; the type signature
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
pub struct ExpandResult {
    /// The given folded text with the stubs replaced, when a text was given.
    pub text: Option<String>,
    pub regions: Vec<ExpandedRegion>,
}

impl ExpandResult {
    /*
    Purpose: The method `ExpandResult::to_json` converts the value json. It belongs to the folder
    module, which folds source files into token-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the application layer, which orchestrates domain rules and
    ports into use cases without touching storage directly.

    Parameters: None. `ExpandResult::to_json` takes no arguments besides the `&self` receiver.

    Input Validation: Check `let Some(text) = &self.text` and take the early branch when it holds.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `ExpandResult::to_json` ends. No partially built value is ever returned.

    Side Effects: None. `ExpandResult::to_json` is pure.

    Error Handling: `ExpandResult::to_json` has no failure path that returns an error; inputs that
    cannot be handled fall back to a well-defined default value.

    Thread Safety: `ExpandResult::to_json` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `ExpandResult::to_json` needs no live service to test; tests build its inputs
    in memory and compare the result directly.

    Usage Context:
    - called by the folder presentation layer when a request needs to json
    - used in tests to exercise to json without the full engine

    Visibility: `ExpandResult::to_json` is public API of the folder application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `ExpandResult::to_json` does not panic.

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
        let mut out = Json::obj([(
            "regions",
            Json::arr(self.regions.iter().map(|r| {
                Json::obj([
                    ("id", Json::from(&r.id)),
                    ("path", Json::from(&r.path)),
                    ("start_line", Json::from(r.start_line)),
                    ("end_line", Json::from(r.end_line)),
                    ("original", Json::from(&r.original)),
                ])
            })),
        )]);
        if let Some(text) = &self.text {
            out.insert("text", Json::from(text));
        }
        out
    }
}
