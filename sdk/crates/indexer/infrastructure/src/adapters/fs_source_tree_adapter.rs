//! Walks the repository from disk, honoring nested `.gitignore` files and
//! `.git/info/exclude`, never following symbolic links.

use std::fs;
use std::path::{Component, Path, PathBuf};

use indexer_domain::{FileIsIndexable, IgnoreRules, SourceTree, WalkedFile};
use shared_api_domain::{EngineError, ErrorCode};

/*
Description: `FsSourceTreeAdapter` is the fs source tree adapter type of the indexer infrastructure
layer. It belongs to the indexer module, which walks the workspace, parses supported source files
with tree-sitter and records their symbols and references in the local index. It sits in the
infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter and
git. This keeps the behaviour of `FsSourceTreeAdapter` explicit for every caller in the indexer
module. The indexer module walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Implements: `SourceTree` - implemented in this file for `FsSourceTreeAdapter`.

Technical Details: `FsSourceTreeAdapter` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own.

Integration Approach: `FsSourceTreeAdapter` has the integration approach expected of the indexer
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: Building or reading a `FsSourceTreeAdapter` value costs no more than its
fields; the cost of each method is stated on that method.

Error Handling: `FsSourceTreeAdapter` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Fields: `FsSourceTreeAdapter` has `root` (`PathBuf`).

Methods:
- `new` - new
- `resolve` - resolve
- `walk` - walk
- `list_files` - list files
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
pub struct FsSourceTreeAdapter {
    root: PathBuf,
}

impl FsSourceTreeAdapter {
    /*
    Description: The method `FsSourceTreeAdapter::new` constructs a new value. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsSourceTreeAdapter::new` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `FsSourceTreeAdapter::new` performs no external operation; it works on values already in
      memory

    Data Serialization: `FsSourceTreeAdapter::new` derives its result from its inputs; it does not
    convert between a stored or wire form and domain values.

    Validation Steps:
    - `FsSourceTreeAdapter::new` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `FsSourceTreeAdapter::new` performs no I/O and changes no shared state

    Technical Errors:
    - `FsSourceTreeAdapter::new` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `FsSourceTreeAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FsSourceTreeAdapter::new` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsSourceTreeAdapter::new` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `FsSourceTreeAdapter::new` is an associated function with no receiver and keeps
    no global or static mutable state, so concurrent calls with independent arguments are safe.

    Retry Handling: `FsSourceTreeAdapter::new` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsSourceTreeAdapter::new` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `impl Into<PathBuf>`, accepted generically through `impl Trait`

    Returns: `FsSourceTreeAdapter`, owned by the caller.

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
    pub fn new(root: impl Into<PathBuf>) -> FsSourceTreeAdapter {
        FsSourceTreeAdapter { root: root.into() }
    }

    /*
    Description: Resolves a repository-relative path, rejecting absolute paths and `..` escapes. It
    belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `FsSourceTreeAdapter::resolve` reads filesystem metadata to canonicalize paths, so
    its result depends on that external state as well as on its arguments.

    External Operations:
    - `FsSourceTreeAdapter::resolve` reads filesystem metadata to canonicalize paths

    Data Serialization: `FsSourceTreeAdapter::resolve` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - Reject empty strings, NUL bytes, absolute paths, `..` components, `.`-only paths, and
      symlinks (including dangling symlinks) whose canonical target escapes the repository root.

    Side Effects:
    - `FsSourceTreeAdapter::resolve` reads filesystem metadata to canonicalize paths

    Technical Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre/Post Conditions: Before the call the inputs of `FsSourceTreeAdapter::resolve` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: The cost of `FsSourceTreeAdapter::resolve` is dominated by I/O: it reads filesystem
    metadata to canonicalize paths.

    Thread Safety: `FsSourceTreeAdapter::resolve` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Retry Handling: `FsSourceTreeAdapter::resolve` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsSourceTreeAdapter::resolve` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `&Path`, borrowed for the duration of the call
    - `relative` - the relative of type `&str`, borrowed for the duration of the call

    Returns: `Result<PathBuf, EngineError>`, carrying `PathBuf` on success or `EngineError` when the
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
    pub fn resolve(root: &Path, relative: &str) -> Result<PathBuf, EngineError> {
        let rel = Path::new(relative);
        let mut has_normal = false;
        let mut bad_component = false;
        for component in rel.components() {
            match component {
                Component::Normal(_) => has_normal = true,
                Component::CurDir => {}
                _ => bad_component = true,
            }
        }
        if relative.is_empty()
            || relative.contains('\0')
            || rel.is_absolute()
            || bad_component
            || !has_normal
        {
            return Err(EngineError::validation(format!(
                "`{relative}` must be a repository-relative path without `..`"
            )));
        }
        let full = root.join(rel);
        let Ok(canonical_root) = root.canonicalize() else {
            // Nothing exists under a missing root, so no symlink can redirect the path.
            return Ok(full);
        };
        // The deepest entry that exists, a dangling symlink included, must resolve inside the
        // root; otherwise a symlink in the workspace would let a read or write escape it.
        let escapes = || {
            EngineError::validation(format!(
                "`{relative}` resolves outside the repository root through a symlink"
            ))
        };
        let existing = full
            .ancestors()
            .find(|p| p.symlink_metadata().is_ok())
            .ok_or_else(escapes)?;
        let canonical = existing.canonicalize().map_err(|_| escapes())?;
        if !canonical.starts_with(&canonical_root) {
            return Err(escapes());
        }
        Ok(full)
    }

    /*
    Description: The method `FsSourceTreeAdapter::walk` computes the walk result from its arguments.
    It belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `FsSourceTreeAdapter::walk` walks the workspace directory tree and reads `.gitignore`
    files, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `FsSourceTreeAdapter::walk` touches the filesystem under the workspace or cache root

    Data Serialization: `FsSourceTreeAdapter::walk` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - Check `let Ok(content) = fs::read_to_string(dir.join(".gitignore"))` and take the early branch
      when it holds.
    - When a subdirectory cannot be read, skip it; only a failure to read the root directory itself
      is an error.
    - Check `file_type.is_symlink()` and take the early branch when it holds.
    - Check `rel.is_empty()` and take the early branch when it holds.

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `FsSourceTreeAdapter::walk` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsSourceTreeAdapter::walk` cost is dominated by filesystem reads, which grow
    linearly with the bytes it touches.

    Thread Safety: `FsSourceTreeAdapter::walk` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `FsSourceTreeAdapter::walk` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsSourceTreeAdapter::walk` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `dir` - the dir of type `&Path`, borrowed for the duration of the call
    - `rel` - the rel of type `&str`, borrowed for the duration of the call
    - `rules` - the rules of type `&mut IgnoreRules`, borrowed for the duration of the call
    - `out` - the out of type `&mut Vec<WalkedFile>`, borrowed for the duration of the call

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
    fn walk(
        &self,
        dir: &Path,
        rel: &str,
        rules: &mut IgnoreRules,
        out: &mut Vec<WalkedFile>,
    ) -> Result<(), EngineError> {
        if let Ok(content) = fs::read_to_string(dir.join(".gitignore")) {
            rules.add_gitignore(rel, &content);
        }
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(_) if !rel.is_empty() => return Ok(()),
            Err(e) => {
                return Err(EngineError::internal(format!(
                    "cannot read {}: {e}",
                    dir.display()
                )));
            }
        };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            let child_rel = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            if file_type.is_dir() {
                if !rules.is_ignored(&child_rel, true) {
                    self.walk(&entry.path(), &child_rel, rules, out)?;
                }
            } else if file_type.is_file() && !rules.is_ignored(&child_rel, false) {
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                if let Some(language) = FileIsIndexable::language_of(&child_rel, size) {
                    out.push(WalkedFile {
                        path: child_rel,
                        language,
                        size,
                    });
                }
            }
        }
        Ok(())
    }
}

impl SourceTree for FsSourceTreeAdapter {
    /*
    Description: The method `FsSourceTreeAdapter::list_files` looks up files. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsSourceTreeAdapter::list_files` walks the workspace directory tree and reads
    `.gitignore` files, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `FsSourceTreeAdapter::list_files` touches the filesystem under the workspace or cache root

    Data Serialization: `FsSourceTreeAdapter::list_files` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - Check `!self.root.is_dir()` and take the early branch when it holds.
    - Check `let Ok(exclude) = fs::read_to_string(self.root.join(".git/info/exclude"))` and take the
      early branch when it holds.

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `FsSourceTreeAdapter::list_files` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `FsSourceTreeAdapter::list_files` cost is dominated by filesystem reads, which grow
    linearly with the bytes it touches.

    Thread Safety: `FsSourceTreeAdapter::list_files` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `FsSourceTreeAdapter::list_files` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsSourceTreeAdapter::list_files` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `FsSourceTreeAdapter::list_files` takes no arguments besides the `&self`
    receiver.

    Returns: `Result<Vec<WalkedFile>, EngineError>`, carrying `Vec<WalkedFile>` on success or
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
    fn list_files(&self) -> Result<Vec<WalkedFile>, EngineError> {
        if !self.root.is_dir() {
            return Err(EngineError::validation(format!(
                "repository root {} is not a directory",
                self.root.display()
            )));
        }
        let mut rules = IgnoreRules::new();
        if let Ok(exclude) = fs::read_to_string(self.root.join(".git/info/exclude")) {
            rules.add_gitignore("", &exclude);
        }
        let mut out = Vec::new();
        self.walk(&self.root, "", &mut rules, &mut out)?;
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }

    /*
    Description: The method `FsSourceTreeAdapter::read` looks up the value. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `FsSourceTreeAdapter::read` reads a file under the repository root, so its result
    depends on that external state as well as on its arguments.

    External Operations:
    - `FsSourceTreeAdapter::read` touches the filesystem under the workspace or cache root

    Data Serialization: `FsSourceTreeAdapter::read` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - Check `e.kind() == std::io::ErrorKind::NotFound` and take the early branch when it holds.

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `EngineError` with code `ValidationFailed`, returned when the validation failed case occurs
    - `EngineError` with code `Internal`, returned when the internal case occurs
    - any `EngineError` propagated unchanged from a nested fallible call

    Domain Errors:
    - `EngineError` with code `ValidationFailed`, returned when the validation failed case occurs
    - `EngineError` with code `Internal`, returned when the internal case occurs
    - any `EngineError` propagated unchanged from a nested fallible call

    Pre/Post Conditions: Before the call the inputs of `FsSourceTreeAdapter::read` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FsSourceTreeAdapter::read` cost is dominated by filesystem reads, which grow
    linearly with the bytes it touches.

    Thread Safety: `FsSourceTreeAdapter::read` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `FsSourceTreeAdapter::read` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `FsSourceTreeAdapter::read` follows the workspace rules for layering, typed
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
        let full = Self::resolve(&self.root, path)?;
        fs::read(&full).map_err(|e| {
            EngineError::new(
                if e.kind() == std::io::ErrorKind::NotFound {
                    ErrorCode::ValidationFailed
                } else {
                    ErrorCode::Internal
                },
                format!("cannot read {path}: {e}"),
            )
        })
    }
}
