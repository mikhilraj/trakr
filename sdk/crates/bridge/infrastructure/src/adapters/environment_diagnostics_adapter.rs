use std::path::PathBuf;
use std::process::Command;

use bridge_domain::{DiagnosticCheck, Diagnostics, HostKind};
use indexer_domain::SourceParser;
use indexer_infrastructure::{TreeSitterParserAdapter, open_index_db};
use shared_api_domain::Language;
use shared_api_domain::identity::{INDEX_DB_FILE, PRODUCT_NAME, STATE_DIR};

/*
Description: Checks git, SQLite with FTS5, the five grammars and the host registrations. It belongs
to the bridge module, which exposes the engine to coding agents through the command-line interface
and the stdio MCP server. It sits in the infrastructure layer, which implements domain ports against
SQLite, the filesystem, tree-sitter and git. This keeps the behaviour of
`EnvironmentDiagnosticsAdapter` explicit for every caller in the bridge module. The bridge module
exposes the engine to coding agents through the command-line interface and the stdio MCP server.

Implements: `Diagnostics` - implemented in this file for `EnvironmentDiagnosticsAdapter`.

Technical Details: `EnvironmentDiagnosticsAdapter` follows the workspace rules for layering, typed
errors and no inline literals, and depends only on the layers below its own.

Integration Approach: `EnvironmentDiagnosticsAdapter` has the integration approach expected of the
bridge infrastructure layer and adds no special behaviour of its own.

Performance Considerations: Building or reading a `EnvironmentDiagnosticsAdapter` value costs no
more than its fields; the cost of each method is stated on that method.

Error Handling: `EnvironmentDiagnosticsAdapter` itself has no failure mode; the operations that use
it return `Result` values with the engine error codes.

Fields: `EnvironmentDiagnosticsAdapter` has `root` (`PathBuf`).

Methods:
- `new` - new
- `run` - run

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
pub struct EnvironmentDiagnosticsAdapter {
    root: PathBuf,
}

impl EnvironmentDiagnosticsAdapter {
    /*
    Description: The method `EnvironmentDiagnosticsAdapter::new` constructs a new value. It belongs
    to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the infrastructure layer, which implements domain
    ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `EnvironmentDiagnosticsAdapter::new` reads its inputs, applies the bridge rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `EnvironmentDiagnosticsAdapter::new` performs no external operation; it works on values
      already in memory

    Data Serialization: `EnvironmentDiagnosticsAdapter::new` derives its result from its inputs; it
    does not convert between a stored or wire form and domain values.

    Validation Steps:
    - `EnvironmentDiagnosticsAdapter::new` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `EnvironmentDiagnosticsAdapter::new` performs no I/O and changes no shared state

    Technical Errors:
    - `EnvironmentDiagnosticsAdapter::new` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `EnvironmentDiagnosticsAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `EnvironmentDiagnosticsAdapter::new` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `EnvironmentDiagnosticsAdapter::new` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `EnvironmentDiagnosticsAdapter::new` is an associated function with no receiver
    and keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Retry Handling: `EnvironmentDiagnosticsAdapter::new` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `EnvironmentDiagnosticsAdapter::new` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `impl Into<PathBuf>`, accepted generically through `impl Trait`

    Returns: `EnvironmentDiagnosticsAdapter`, owned by the caller.

    Generics: `root` is `impl Into<PathBuf>`, so each call is monomorphised for the concrete
    argument type.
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
    pub fn new(root: impl Into<PathBuf>) -> EnvironmentDiagnosticsAdapter {
        EnvironmentDiagnosticsAdapter { root: root.into() }
    }
}

const SAMPLES: [(Language, &str, &str); 5] = [
    (Language::Rust, "a.rs", "fn a() { b() }"),
    (Language::TypeScript, "a.ts", "function a() { b(); }"),
    (Language::Python, "a.py", "def a():\n    b()\n"),
    (Language::Kotlin, "a.kt", "fun a() { b() }"),
    (Language::Swift, "a.swift", "func a() { b() }"),
];

/*
Purpose: The function `check` validates the input. It belongs to the bridge module, which exposes
the engine to coding agents through the command-line interface and the stdio MCP server. It sits in
the infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
and git.

Parameters:
- `name` - the name of type `&str`, borrowed for the duration of the call
- `ok` - the ok of type `bool`, taken by value
- `required` - the required of type `bool`, taken by value
- `detail` - the detail of type `impl Into<String>`, accepted generically through `impl Trait`

Transformation Logic: `check` derives its result from its inputs; it does not convert between a
stored or wire form and domain values. This keeps the behaviour of `check` explicit for every caller
in the bridge module.

Return Value: `DiagnosticCheck`, owned by the caller. The caller owns the returned value and may
keep it after `check` ends. No partially built value is ever returned.

Error Handling: `check` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `check` explicit for every
caller in the bridge module.

Side Effects: None. `check` is pure.

Thread Safety: `check` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the adapter code in this file when it needs check
- used in tests to exercise check without the full engine

Panics: None. `check` does not panic.

Generics: `detail` is `impl Into<String>`, so each call is monomorphised for the concrete argument
type.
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
fn check(name: &str, ok: bool, required: bool, detail: impl Into<String>) -> DiagnosticCheck {
    DiagnosticCheck {
        name: name.to_string(),
        ok,
        required,
        detail: detail.into(),
    }
}

impl Diagnostics for EnvironmentDiagnosticsAdapter {
    /*
    Description: The method `EnvironmentDiagnosticsAdapter::run` runs the operation. It belongs to
    the bridge module, which exposes the engine to coding agents through the command-line interface
    and the stdio MCP server. It sits in the infrastructure layer, which implements domain ports
    against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `EnvironmentDiagnosticsAdapter::run` starts child processes, reads files under the
    root and queries the local SQLite index, so its result depends on that external state as well as
    on its arguments.

    External Operations:
    - `EnvironmentDiagnosticsAdapter::run` reads or writes rows in the local SQLite index
    - `EnvironmentDiagnosticsAdapter::run` touches the filesystem under the workspace or cache root
    - `EnvironmentDiagnosticsAdapter::run` spawns an external `git` process and captures its output

    Data Serialization: `EnvironmentDiagnosticsAdapter::run` derives its result from its inputs and
    the external state it reads; it does not convert between a stored or wire form and domain
    values.

    Validation Steps:
    - Check `fts5` and take the early branch when it holds.
    - Check `registered` and take the early branch when it holds.

    Side Effects:
    - reads or writes rows in the local SQLite index
    - touches the filesystem under the workspace or cache root
    - spawns an external `git` process and waits for it to finish

    Technical Errors:
    - `EnvironmentDiagnosticsAdapter::run` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `EnvironmentDiagnosticsAdapter::run` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `EnvironmentDiagnosticsAdapter::run` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `EnvironmentDiagnosticsAdapter::run` cost is dominated by the SQLite statements it
    runs; indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `EnvironmentDiagnosticsAdapter::run` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows. The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers
    share it within one thread only.

    Retry Handling: `EnvironmentDiagnosticsAdapter::run` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `EnvironmentDiagnosticsAdapter::run` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `EnvironmentDiagnosticsAdapter::run` takes no arguments besides the `&self`
    receiver.

    Returns: `Vec<DiagnosticCheck>`, owned by the caller.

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
    fn run(&self) -> Vec<DiagnosticCheck> {
        let mut checks = Vec::new();

        let git = Command::new("git").arg("--version").output();
        checks.push(match git {
            Ok(out) if out.status.success() => check(
                "git",
                true,
                false,
                String::from_utf8_lossy(&out.stdout).trim().to_string(),
            ),
            _ => check(
                "git",
                false,
                false,
                "git not found; impact analysis is unavailable",
            ),
        });

        let db = self.root.join(STATE_DIR).join(INDEX_DB_FILE);
        checks.push(match open_index_db(&self.root) {
            Ok(conn) => {
                let version: String = conn.query_row("SELECT sqlite_version()", [], |r| r.get(0)).unwrap_or_default();
                let fts5 = conn
                    .execute_batch("CREATE VIRTUAL TABLE IF NOT EXISTS temp.fts_probe USING fts5(x); DROP TABLE temp.fts_probe;")
                    .is_ok();
                check(
                    "sqlite",
                    fts5,
                    true,
                    format!("SQLite {version}, FTS5 {}, {}", if fts5 { "available" } else { "missing" }, db.display()),
                )
            }
            Err(e) => check("sqlite", false, true, e.to_string()),
        });

        let parser = TreeSitterParserAdapter::new();
        for (language, path, sample) in SAMPLES {
            let result = parser.parse(language, path, sample.as_bytes());
            let ok = result
                .as_ref()
                .is_ok_and(|ex| ex.symbols.len() == 1 && ex.references.len() == 1);
            checks.push(check(
                &format!("grammar:{}", language.as_str()),
                ok,
                true,
                match result {
                    Ok(_) if ok => "parses definitions and calls".to_string(),
                    Ok(_) => "grammar loaded but extraction is incomplete".to_string(),
                    Err(e) => e.to_string(),
                },
            ));
        }

        for host in HostKind::ALL {
            let path = self.root.join(host.config_path());
            let registered = std::fs::read_to_string(&path).is_ok_and(|t| t.contains(PRODUCT_NAME));
            checks.push(check(
                &format!("host:{}", host.as_str()),
                registered,
                false,
                if registered {
                    format!("registered in {}", host.config_path())
                } else {
                    format!("not registered; run `connect --host {}`", host.as_str())
                },
            ));
        }
        checks
    }
}
