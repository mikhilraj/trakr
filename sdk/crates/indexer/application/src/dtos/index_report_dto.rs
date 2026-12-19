use indexer_domain::IndexStats;
use shared_api_domain::{ErrorCode, Json};

/*
Purpose: A file whose parse failed; its previous graph rows are kept. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the application layer, which orchestrates
domain rules and ports into use cases without touching storage directly. This keeps the behaviour of
`FailedFile` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Fields Overview: `path` - the path, stored as `String`. `code` - the code, stored as `ErrorCode`.
`message` - the message, stored as `String`. This keeps the behaviour of `FailedFile` explicit for
every caller in the indexer module.

Domain Model Differences:
- `FailedFile` keeps the indexer module rules in one place so every caller applies them the same way
- `FailedFile` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Serialization Support: `FailedFile` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Validation Rules: None. `FailedFile` performs no validation of its own.

Usage Context:
- called by the indexer presentation layer when a request needs failed file
- used in tests to exercise failed file without the full engine

API Stability: `FailedFile` is public API of the indexer application crate; changing its signature
is a breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `FailedFile`; the type signature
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
pub struct FailedFile {
    pub path: String,
    pub code: ErrorCode,
    pub message: String,
}

/*
Purpose: The outcome of one indexing run. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the application layer, which orchestrates domain rules and ports into
use cases without touching storage directly. This keeps the behaviour of `IndexReport` explicit for
every caller in the indexer module. The indexer module walks the workspace, parses supported source
files with tree-sitter and records their symbols and references in the local index.

Fields Overview: `scanned` - the scanned, stored as `u64`. `indexed` - the indexed, stored as `u64`.
`unchanged` - the unchanged, stored as `u64`. `removed` - the removed, stored as `u64`. `failed` -
the failed, stored as `Vec<FailedFile>`. `stats` - the stats, stored as `IndexStats`.

Domain Model Differences:
- `IndexReport` keeps the indexer module rules in one place so every caller applies them the same
  way
- `IndexReport` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Serialization Support: `IndexReport` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Validation Rules: None. `IndexReport` performs no validation of its own.

Usage Context:
- called by the indexer presentation layer when a request needs index report
- used in tests to exercise index report without the full engine

API Stability: `IndexReport` is public API of the indexer application crate; changing its signature
is a breaking change for its callers within the workspace.

Documentation: This block is the structured documentation of `IndexReport`; the type signature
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
#[derive(Debug, Clone, Default)]
pub struct IndexReport {
    pub scanned: u64,
    pub indexed: u64,
    pub unchanged: u64,
    pub removed: u64,
    pub failed: Vec<FailedFile>,
    pub stats: IndexStats,
}

impl IndexReport {
    /*
    Purpose: The method `IndexReport::to_json` converts the value json. It belongs to the indexer
    module, which walks the workspace, parses supported source files with tree-sitter and records
    their symbols and references in the local index. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters: None. `IndexReport::to_json` takes no arguments besides the `&self` receiver.

    Input Validation: None. `IndexReport::to_json` performs no validation of its own.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `IndexReport::to_json` ends. No partially built value is ever returned.

    Side Effects: None. `IndexReport::to_json` is pure.

    Error Handling: `IndexReport::to_json` has no failure path that returns an error; inputs that
    cannot be handled fall back to a well-defined default value.

    Thread Safety: `IndexReport::to_json` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `IndexReport::to_json` needs no live service to test; tests build its inputs in
    memory and compare the result directly.

    Usage Context:
    - called by the indexer presentation layer when a request needs to json
    - used in tests to exercise to json without the full engine

    Visibility: `IndexReport::to_json` is public API of the indexer application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `IndexReport::to_json` does not panic.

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
            ("scanned", Json::from(self.scanned)),
            ("indexed", Json::from(self.indexed)),
            ("unchanged", Json::from(self.unchanged)),
            ("removed", Json::from(self.removed)),
            (
                "failed",
                Json::arr(self.failed.iter().map(|f| {
                    Json::obj([
                        ("path", Json::from(&f.path)),
                        ("code", Json::from(f.code.as_str())),
                        ("message", Json::from(&f.message)),
                    ])
                })),
            ),
            ("files", Json::from(self.stats.files)),
            ("symbols", Json::from(self.stats.symbols)),
            ("references", Json::from(self.stats.references)),
            (
                "languages",
                Json::obj(
                    self.stats
                        .by_language
                        .iter()
                        .map(|(l, n)| (l.as_str(), Json::from(*n))),
                ),
            ),
        ])
    }
}
