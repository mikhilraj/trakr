use std::fs;
use std::path::PathBuf;

use deps_domain::ProjectFiles;
use indexer_infrastructure::FsSourceTreeAdapter;
use shared_api_domain::EngineError;

/*
Description: `FsProjectFilesAdapter` is the fs project files adapter type of the deps infrastructure
layer. It belongs to the deps module, which resolves lockfile-exact dependency versions and serves
their documentation from local package caches without network access. It sits in the infrastructure
layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git. This keeps
the behaviour of `FsProjectFilesAdapter` explicit for every caller in the deps module. The deps
module resolves lockfile-exact dependency versions and serves their documentation from local package
caches without network access.

Implements: `ProjectFiles` - implemented in this file for `FsProjectFilesAdapter`.

Technical Details: `FsProjectFilesAdapter` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own.

Integration Approach: `FsProjectFilesAdapter` has the integration approach expected of the deps
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: Building or reading a `FsProjectFilesAdapter` value costs no more than
its fields; the cost of each method is stated on that method.

Error Handling: `FsProjectFilesAdapter` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Fields: `FsProjectFilesAdapter` has `root` (`PathBuf`).

Methods:
- `new` - new
- `read_text` - read text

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
pub struct FsProjectFilesAdapter {
    root: PathBuf,
}

impl FsProjectFilesAdapter {
    /*
    Description: The method `FsProjectFilesAdapter::new` constructs a new value. It belongs to the
    deps module, which resolves lockfile-exact dependency versions and serves their documentation
    from local package caches without network access. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsProjectFilesAdapter::new` reads its inputs, applies the deps rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `FsProjectFilesAdapter::new` performs no external operation; it works on values already in
      memory

    Data Serialization: `FsProjectFilesAdapter::new` derives its result from its inputs; it does not
    convert between a stored or wire form and domain values.

    Validation Steps:
    - `FsProjectFilesAdapter::new` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `FsProjectFilesAdapter::new` performs no I/O and changes no shared state

    Technical Errors:
    - `FsProjectFilesAdapter::new` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `FsProjectFilesAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FsProjectFilesAdapter::new` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsProjectFilesAdapter::new` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `FsProjectFilesAdapter::new` is an associated function with no receiver and keeps
    no global or static mutable state, so concurrent calls with independent arguments are safe.

    Retry Handling: `FsProjectFilesAdapter::new` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsProjectFilesAdapter::new` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `impl Into<PathBuf>`, accepted generically through `impl Trait`

    Returns: `FsProjectFilesAdapter`, owned by the caller.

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
    pub fn new(root: impl Into<PathBuf>) -> FsProjectFilesAdapter {
        FsProjectFilesAdapter { root: root.into() }
    }
}

impl ProjectFiles for FsProjectFilesAdapter {
    /*
    Description: The method `FsProjectFilesAdapter::read_text` looks up text. It belongs to the deps
    module, which resolves lockfile-exact dependency versions and serves their documentation from
    local package caches without network access. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsProjectFilesAdapter::read_text` reads a file under the repository root, so its
    result depends on that external state as well as on its arguments.

    External Operations:
    - `FsProjectFilesAdapter::read_text` touches the filesystem under the workspace or cache root

    Data Serialization: `FsProjectFilesAdapter::read_text` derives its result from its inputs and
    the external state it reads; it does not convert between a stored or wire form and domain
    values.

    Validation Steps:
    - `FsProjectFilesAdapter::read_text` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `FsProjectFilesAdapter::read_text` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `FsProjectFilesAdapter::read_text` cost is dominated by filesystem reads, which
    grow linearly with the bytes it touches.

    Thread Safety: `FsProjectFilesAdapter::read_text` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `FsProjectFilesAdapter::read_text` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsProjectFilesAdapter::read_text` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call

    Returns: `Result<Option<String>, EngineError>`, carrying `Option<String>` on success or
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
    fn read_text(&self, path: &str) -> Result<Option<String>, EngineError> {
        let full = FsSourceTreeAdapter::resolve(&self.root, path)?;
        match fs::read_to_string(&full) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(EngineError::internal(format!("cannot read {path}: {e}"))),
        }
    }
}
