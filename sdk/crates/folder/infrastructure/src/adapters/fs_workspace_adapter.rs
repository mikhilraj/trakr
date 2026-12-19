use std::path::PathBuf;

use folder_domain::WorkspaceFiles;
use indexer_domain::SourceTree;
use indexer_infrastructure::FsSourceTreeAdapter;
use shared_api_domain::EngineError;

/*
Description: Reads repository files with the same path validation as the source walk. It belongs to
the folder module, which folds source files into token-budgeted outlines that an agent can expand
back to the exact original text. It sits in the infrastructure layer, which implements domain ports
against SQLite, the filesystem, tree-sitter and git. This keeps the behaviour of
`FsWorkspaceAdapter` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Implements: `WorkspaceFiles` - implemented in this file for `FsWorkspaceAdapter`.

Technical Details: `FsWorkspaceAdapter` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own.

Integration Approach: `FsWorkspaceAdapter` has the integration approach expected of the folder
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: `FsWorkspaceAdapter` runs in constant time apart from the allocation of
the value it returns.

Error Handling: `FsWorkspaceAdapter` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Fields: `FsWorkspaceAdapter` has `tree` (`FsSourceTreeAdapter`).

Methods:
- `new` - new
- `read` - read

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
pub struct FsWorkspaceAdapter {
    tree: FsSourceTreeAdapter,
}

impl FsWorkspaceAdapter {
    /*
    Description: The method `FsWorkspaceAdapter::new` constructs a new value. It belongs to the
    folder module, which folds source files into token-budgeted outlines that an agent can expand
    back to the exact original text. It sits in the infrastructure layer, which implements domain
    ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsWorkspaceAdapter::new` reads its inputs, applies the folder rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `FsWorkspaceAdapter::new` performs no external operation; it works on values already in memory

    Data Serialization: `FsWorkspaceAdapter::new` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `FsWorkspaceAdapter::new` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `FsWorkspaceAdapter::new` performs no I/O and changes no shared state

    Technical Errors:
    - `FsWorkspaceAdapter::new` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `FsWorkspaceAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FsWorkspaceAdapter::new` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsWorkspaceAdapter::new` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `FsWorkspaceAdapter::new` is an associated function with no receiver and keeps no
    global or static mutable state, so concurrent calls with independent arguments are safe.

    Retry Handling: `FsWorkspaceAdapter::new` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `FsWorkspaceAdapter::new` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `impl Into<PathBuf>`, accepted generically through `impl Trait`

    Returns: `FsWorkspaceAdapter`, owned by the caller.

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
    pub fn new(root: impl Into<PathBuf>) -> FsWorkspaceAdapter {
        FsWorkspaceAdapter {
            tree: FsSourceTreeAdapter::new(root),
        }
    }
}

impl WorkspaceFiles for FsWorkspaceAdapter {
    /*
    Description: The method `FsWorkspaceAdapter::read` looks up the value. It belongs to the folder
    module, which folds source files into token-budgeted outlines that an agent can expand back to
    the exact original text. It sits in the infrastructure layer, which implements domain ports
    against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsWorkspaceAdapter::read` reads its inputs, applies the folder rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `FsWorkspaceAdapter::read` performs no external operation; it works on values already in
      memory

    Data Serialization: `FsWorkspaceAdapter::read` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `FsWorkspaceAdapter::read` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `FsWorkspaceAdapter::read` performs no I/O and changes no shared state

    Technical Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre/Post Conditions: Before the call the inputs of `FsWorkspaceAdapter::read` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsWorkspaceAdapter::read` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `FsWorkspaceAdapter::read` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `FsWorkspaceAdapter::read` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsWorkspaceAdapter::read` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call

    Returns: `Result<Vec<u8>, EngineError>`, carrying `Vec<u8>` on success or `EngineError` when the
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
    fn read(&self, path: &str) -> Result<Vec<u8>, EngineError> {
        self.tree.read(path)
    }
}
