use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bridge_domain::{HostConfigFiles, HostKind};
use indexer_infrastructure::FsSourceTreeAdapter;
use shared_api_domain::EngineError;

/*
Description: Project-scoped host config files under the repository root; host detection looks at the
user's home directory and `PATH`. It belongs to the bridge module, which exposes the engine to
coding agents through the command-line interface and the stdio MCP server. It sits in the
infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter and
git. This keeps the behaviour of `FsHostConfigAdapter` explicit for every caller in the bridge
module. The bridge module exposes the engine to coding agents through the command-line interface and
the stdio MCP server.

Implements: `HostConfigFiles` - implemented in this file for `FsHostConfigAdapter`.

Technical Details: `FsHostConfigAdapter` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own.

Integration Approach: `FsHostConfigAdapter` has the integration approach expected of the bridge
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: Building or reading a `FsHostConfigAdapter` value costs no more than its
fields; the cost of each method is stated on that method.

Error Handling: `FsHostConfigAdapter` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Fields: `FsHostConfigAdapter` has `root` (`PathBuf`), `home` (`Option<PathBuf>`).

Methods:
- `new` - new
- `on_path` - on path
- `read` - read
- `write` - write
- `detected` - detected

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
pub struct FsHostConfigAdapter {
    root: PathBuf,
    home: Option<PathBuf>,
}

impl FsHostConfigAdapter {
    /*
    Description: The method `FsHostConfigAdapter::new` constructs a new value. It belongs to the
    bridge module, which exposes the engine to coding agents through the command-line interface and
    the stdio MCP server. It sits in the infrastructure layer, which implements domain ports against
    SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsHostConfigAdapter::new` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `FsHostConfigAdapter::new` reads and writes nothing outside memory; it works on its arguments

    Data Serialization: `FsHostConfigAdapter::new` derives its result from its inputs; it does not
    convert between a stored or wire form and domain values.

    Validation Steps:
    - `FsHostConfigAdapter::new` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `FsHostConfigAdapter::new` reads and writes nothing outside memory

    Technical Errors:
    - `FsHostConfigAdapter::new` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `FsHostConfigAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FsHostConfigAdapter::new` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsHostConfigAdapter::new` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `FsHostConfigAdapter::new` is an associated function with no receiver and keeps
    no global or static mutable state, so concurrent calls with independent arguments are safe.

    Retry Handling: `FsHostConfigAdapter::new` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsHostConfigAdapter::new` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `impl Into<PathBuf>`, accepted generically through `impl Trait`
    - `home` - the home of type `Option<PathBuf>`, taken by value

    Returns: `FsHostConfigAdapter`, owned by the caller.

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
    pub fn new(root: impl Into<PathBuf>, home: Option<PathBuf>) -> FsHostConfigAdapter {
        FsHostConfigAdapter {
            root: root.into(),
            home,
        }
    }

    /*
    Description: The method `FsHostConfigAdapter::on_path` computes the on path result from its
    arguments. It belongs to the bridge module, which exposes the engine to coding agents through
    the command-line interface and the stdio MCP server. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsHostConfigAdapter::on_path` reads the `PATH` environment variable and checks the
    filesystem, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `FsHostConfigAdapter::on_path` reads the `PATH` environment variable and checks the filesystem

    Data Serialization: `FsHostConfigAdapter::on_path` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - `FsHostConfigAdapter::on_path` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `FsHostConfigAdapter::on_path` reads the `PATH` environment variable and checks the filesystem

    Technical Errors:
    - `FsHostConfigAdapter::on_path` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `FsHostConfigAdapter::on_path` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FsHostConfigAdapter::on_path` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsHostConfigAdapter::on_path` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `FsHostConfigAdapter::on_path` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Retry Handling: `FsHostConfigAdapter::on_path` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsHostConfigAdapter::on_path` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `binary` - the binary of type `&str`, borrowed for the duration of the call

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
    fn on_path(binary: &str) -> bool {
        std::env::var_os("PATH")
            .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(binary).is_file()))
            .unwrap_or(false)
    }
}

impl HostConfigFiles for FsHostConfigAdapter {
    /*
    Description: The method `FsHostConfigAdapter::read` looks up the value. It belongs to the bridge
    module, which exposes the engine to coding agents through the command-line interface and the
    stdio MCP server. It sits in the infrastructure layer, which implements domain ports against
    SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsHostConfigAdapter::read` reads a file under the repository root, so its result
    depends on that external state as well as on its arguments.

    External Operations:
    - `FsHostConfigAdapter::read` touches the filesystem under the workspace or cache root

    Data Serialization: `FsHostConfigAdapter::read` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - `FsHostConfigAdapter::read` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `FsHostConfigAdapter::read` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsHostConfigAdapter::read` cost is dominated by filesystem reads, which grow
    linearly with the bytes it touches.

    Thread Safety: `FsHostConfigAdapter::read` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `FsHostConfigAdapter::read` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsHostConfigAdapter::read` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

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
    fn read(&self, path: &str) -> Result<Option<String>, EngineError> {
        let full = FsSourceTreeAdapter::resolve(&self.root, path)?;
        match fs::read_to_string(&full) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(EngineError::internal(format!("cannot read {path}: {e}"))),
        }
    }

    /*
    Description: Writes through a temporary file and a rename so a crash never leaves half a config.
    It belongs to the bridge module, which exposes the engine to coding agents through the
    command-line interface and the stdio MCP server. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsHostConfigAdapter::write` creates directories and writes a file under the
    repository root, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `FsHostConfigAdapter::write` touches the filesystem under the workspace or cache root

    Data Serialization: `FsHostConfigAdapter::write` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - Check `let Some(parent) = full.parent()` and take the early branch when it holds.

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `FsHostConfigAdapter::write` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsHostConfigAdapter::write` cost is dominated by filesystem writes and atomic
    rename, which grow linearly with the bytes it writes.

    Thread Safety: `FsHostConfigAdapter::write` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `FsHostConfigAdapter::write` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsHostConfigAdapter::write` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `content` - the content of type `&str`, borrowed for the duration of the call

    Returns: `Result<(), EngineError>`, carrying `()` on success or `EngineError` when the operation
    is refused.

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
    fn write(&self, path: &str, content: &str) -> Result<(), EngineError> {
        let full = FsSourceTreeAdapter::resolve(&self.root, path)?;
        let parent = full
            .parent()
            .ok_or_else(|| EngineError::validation(format!("`{path}` has no parent directory")))?;
        fs::create_dir_all(parent).map_err(|e| {
            EngineError::internal(format!("cannot create {}: {e}", parent.display()))
        })?;
        // Resolving again after the directories exist checks that no parent directory is a
        // symlink leading out of the root.
        let full = FsSourceTreeAdapter::resolve(&self.root, path)?;
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let file_name = full
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let tmp = parent.join(format!(".{file_name}.{}.{nanos}.tmp", std::process::id()));
        // `create_new` refuses an existing path, so a planted file or symlink is never followed.
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| EngineError::internal(format!("cannot create {}: {e}", tmp.display())))?;
        if let Err(e) = file.write_all(content.as_bytes()) {
            drop(file);
            let _ = fs::remove_file(&tmp);
            return Err(EngineError::internal(format!(
                "cannot write {}: {e}",
                tmp.display()
            )));
        }
        drop(file);
        fs::rename(&tmp, &full).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            EngineError::internal(format!("cannot replace {path}: {e}"))
        })
    }

    /*
    Description: The method `FsHostConfigAdapter::detected` computes the detected result from its
    arguments. It belongs to the bridge module, which exposes the engine to coding agents through
    the command-line interface and the stdio MCP server. It sits in the infrastructure layer, which
    implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsHostConfigAdapter::detected` checks the filesystem and the `PATH` environment
    variable for the host, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `FsHostConfigAdapter::detected` checks the filesystem and the `PATH` environment variable for
      the host

    Data Serialization: `FsHostConfigAdapter::detected` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - `FsHostConfigAdapter::detected` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `FsHostConfigAdapter::detected` checks the filesystem and the `PATH` environment variable for
      the host

    Technical Errors:
    - `FsHostConfigAdapter::detected` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `FsHostConfigAdapter::detected` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FsHostConfigAdapter::detected` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: The cost of `FsHostConfigAdapter::detected` is dominated by I/O: it checks the
    filesystem and the `PATH` environment variable for the host.

    Thread Safety: `FsHostConfigAdapter::detected` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `FsHostConfigAdapter::detected` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsHostConfigAdapter::detected` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `host` - the host of type `HostKind`, taken by value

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
    fn detected(&self, host: HostKind) -> bool {
        let home_dir = |name: &str| self.home.as_ref().is_some_and(|h| h.join(name).is_dir());
        match host {
            HostKind::ClaudeCode => home_dir(".claude") || Self::on_path("claude"),
            HostKind::Cursor => home_dir(".cursor") || Self::on_path("cursor"),
            HostKind::Codex => home_dir(".codex") || Self::on_path("codex"),
        }
    }
}
