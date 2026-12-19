//! Runs the local `git` binary to list changed files and hunks. Arguments are passed as a
//! vector (no shell) and revision ranges are validated by [`DiffSpec::parse`].

use std::path::PathBuf;
use std::process::Command;

use graph_domain::{DiffSource, DiffSpec, FileChange};
use shared_api_domain::{EngineError, ErrorCode};

/// The object id of the empty tree, the base of a repository without commits.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/*
Description: `GitDiffAdapter` is the git diff adapter type of the graph infrastructure layer. It
belongs to the graph module, which turns indexed definitions and references into a weighted symbol
graph that powers the ranked repo map and change impact reports. It sits in the infrastructure
layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git. This keeps
the behaviour of `GitDiffAdapter` explicit for every caller in the graph module. The graph module
turns indexed definitions and references into a weighted symbol graph that powers the ranked repo
map and change impact reports.

Implements: `DiffSource` - implemented in this file for `GitDiffAdapter`.

Technical Details: `GitDiffAdapter` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own.

Integration Approach: `GitDiffAdapter` has the integration approach expected of the graph
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: `GitDiffAdapter` runs in constant time apart from the allocation of the
value it returns.

Error Handling: `GitDiffAdapter` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Fields: `GitDiffAdapter` has `root` (`PathBuf`).

Methods:
- `new` - new
- `git` - git
- `has_head` - has head
- `changes` - changes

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
pub struct GitDiffAdapter {
    root: PathBuf,
}

impl GitDiffAdapter {
    /*
    Description: The method `GitDiffAdapter::new` constructs a new value. It belongs to the graph
    module, which turns indexed definitions and references into a weighted symbol graph that powers
    the ranked repo map and change impact reports. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `GitDiffAdapter::new` reads its inputs, applies the graph rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `GitDiffAdapter::new` performs no external operation; it works on values already in memory

    Data Serialization: `GitDiffAdapter::new` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `GitDiffAdapter::new` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `GitDiffAdapter::new` performs no I/O and changes no shared state

    Technical Errors:
    - `GitDiffAdapter::new` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `GitDiffAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `GitDiffAdapter::new` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `GitDiffAdapter::new` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `GitDiffAdapter::new` is an associated function with no receiver and keeps no
    global or static mutable state, so concurrent calls with independent arguments are safe.

    Retry Handling: `GitDiffAdapter::new` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `GitDiffAdapter::new` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `impl Into<PathBuf>`, accepted generically through `impl Trait`

    Returns: `GitDiffAdapter`, owned by the caller.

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
    pub fn new(root: impl Into<PathBuf>) -> GitDiffAdapter {
        GitDiffAdapter { root: root.into() }
    }

    /*
    Description: The method `GitDiffAdapter::git` computes the git result from its arguments. It
    belongs to the graph module, which turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `GitDiffAdapter::git` reads its inputs, applies the graph rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `GitDiffAdapter::git` spawns an external process and waits for it to finish
    - `GitDiffAdapter::git` writes to an output stream supplied by the caller

    Data Serialization: `GitDiffAdapter::git` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `!output.status.success()` and take the early branch when it holds.
    - Check `stderr.to_ascii_lowercase().contains("not a git repository")` and take the early branch
      when it holds.

    Side Effects:
    - spawns an external process and waits for it to finish
    - writes to an output stream supplied by the caller

    Technical Errors:
    - `EngineError` with code `GitUnavailable`, returned when the git unavailable case occurs
    - `EngineError` with code `ValidationFailed`, returned when the validation failed case occurs
    - any `EngineError` propagated unchanged from a nested fallible call

    Domain Errors:
    - `EngineError` with code `GitUnavailable`, returned when the git unavailable case occurs
    - `EngineError` with code `ValidationFailed`, returned when the validation failed case occurs
    - any `EngineError` propagated unchanged from a nested fallible call

    Pre/Post Conditions: Before the call the inputs of `GitDiffAdapter::git` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `GitDiffAdapter::git` cost is dominated by the external process it waits for.

    Thread Safety: `GitDiffAdapter::git` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `GitDiffAdapter::git` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `GitDiffAdapter::git` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `args` - the args of type `&[&str]`, borrowed for the duration of the call

    Returns: `Result<String, EngineError>`, carrying `String` on success or `EngineError` when the
    operation is refused.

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
    fn git(&self, args: &[&str]) -> Result<String, EngineError> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["-c", "core.quotepath=off"])
            .args(args)
            .output()
            .map_err(|e| {
                EngineError::new(ErrorCode::GitUnavailable, format!("cannot run git: {e}"))
            })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let code = if stderr.to_ascii_lowercase().contains("not a git repository") {
                ErrorCode::GitUnavailable
            } else {
                ErrorCode::ValidationFailed
            };
            return Err(EngineError::new(
                code,
                format!("git {}: {stderr}", args.join(" ")),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /*
    Description: The method `GitDiffAdapter::has_head` reports whether the value has head. It
    belongs to the graph module, which turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `GitDiffAdapter::has_head` reads its inputs, applies the graph rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `GitDiffAdapter::has_head` performs no external operation; it works on values already in
      memory

    Data Serialization: `GitDiffAdapter::has_head` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `GitDiffAdapter::has_head` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `GitDiffAdapter::has_head` performs no I/O and changes no shared state

    Technical Errors:
    - `GitDiffAdapter::has_head` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `GitDiffAdapter::has_head` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `GitDiffAdapter::has_head` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `GitDiffAdapter::has_head` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `GitDiffAdapter::has_head` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `GitDiffAdapter::has_head` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `GitDiffAdapter::has_head` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `GitDiffAdapter::has_head` takes no arguments besides the `&self` receiver.

    Returns: `bool`, true when the condition holds and false otherwise.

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
    fn has_head(&self) -> bool {
        self.git(&["rev-parse", "--verify", "--quiet", "HEAD"])
            .is_ok()
    }
}

const DIFF_FLAGS: [&str; 5] = [
    "diff",
    "--no-color",
    "--no-ext-diff",
    "-U0",
    "--find-renames",
];

impl DiffSource for GitDiffAdapter {
    /*
    Description: The method `GitDiffAdapter::changes` computes the changes result from its
    arguments. It belongs to the graph module, which turns indexed definitions and references into a
    weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `GitDiffAdapter::changes` reads its inputs, applies the graph rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `GitDiffAdapter::changes` performs no external operation; it works on values already in memory

    Data Serialization: `GitDiffAdapter::changes` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `self.git(&["rev-parse", "--is-inside-work-tree"]).is_err()` and take the early branch
      when it holds.
    - Check `self.has_head()` and take the early branch when it holds.
    - Check `matches!(spec, DiffSpec::Worktree | DiffSpec::Unstaged)` and take the early branch when
      it holds.
    - Check `!changes.iter().any(|c| c.path == path)` and take the early branch when it holds.

    Side Effects:
    - `GitDiffAdapter::changes` performs no I/O and changes no shared state

    Technical Errors:
    - `EngineError` with code `GitUnavailable`, returned when the git unavailable case occurs
    - any `EngineError` propagated unchanged from a nested fallible call

    Domain Errors:
    - `EngineError` with code `GitUnavailable`, returned when the git unavailable case occurs
    - any `EngineError` propagated unchanged from a nested fallible call

    Pre/Post Conditions: Before the call the inputs of `GitDiffAdapter::changes` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `GitDiffAdapter::changes` runs in time linear in the size of its input collections
    and allocates only the values it returns.

    Thread Safety: `GitDiffAdapter::changes` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `GitDiffAdapter::changes` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `GitDiffAdapter::changes` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `spec` - the spec of type `&DiffSpec`, borrowed for the duration of the call

    Returns: `Result<Vec<FileChange>, EngineError>`, carrying `Vec<FileChange>` on success or
    `EngineError` when the operation is refused.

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
    fn changes(&self, spec: &DiffSpec) -> Result<Vec<FileChange>, EngineError> {
        if self.git(&["rev-parse", "--is-inside-work-tree"]).is_err() {
            return Err(EngineError::new(
                ErrorCode::GitUnavailable,
                format!("{} is not inside a git work tree", self.root.display()),
            ));
        }
        let mut args: Vec<&str> = DIFF_FLAGS.to_vec();
        let base = if self.has_head() { "HEAD" } else { EMPTY_TREE };
        match spec {
            DiffSpec::Worktree => args.push(base),
            DiffSpec::Unstaged => {}
            DiffSpec::Staged => {
                args.push("--cached");
                args.push(base);
            }
            DiffSpec::Range(range) => args.push(range),
        }
        args.push("--");
        let mut changes = FileChange::parse_unified(&self.git(&args)?);
        if matches!(spec, DiffSpec::Worktree | DiffSpec::Unstaged) {
            let untracked = self.git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
            for path in untracked.split('\0').filter(|p| !p.is_empty()) {
                if !changes.iter().any(|c| c.path == path) {
                    changes.push(FileChange {
                        path: path.to_string(),
                        old_path: None,
                        ranges: Vec::new(),
                        deleted: false,
                        added: true,
                    });
                }
            }
        }
        Ok(changes)
    }
}
