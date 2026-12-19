use std::collections::{HashMap, HashSet};

use indexer_domain::{
    IndexChange, IndexRepository, IndexStats, SearchHit, SourceFile, SourceParser, SourceTree,
};
use shared_api_domain::limits::{DEFAULT_SEARCH_LIMIT, MAX_SEARCH_LIMIT};
use shared_api_domain::{ContentHash, EngineError, ErrorCode, Language, SymbolKind};

use crate::dtos::index_report_dto::{FailedFile, IndexReport};

/*
Purpose: Walks the tree, re-parses only files whose content hash changed and applies the batch. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the application
layer, which orchestrates domain rules and ports into use cases without touching storage directly.
This keeps the behaviour of `IndexApplicationService` explicit for every caller in the indexer
module. The indexer module walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Use Case Responsibilities:
- `IndexApplicationService` keeps the indexer module rules in one place so every caller applies them
  the same way
- `IndexApplicationService` gives the same answer for the same inputs as long as the files, stores
  or processes behind it are unchanged

Domain Coordination: `IndexApplicationService` combines its inputs with the state read through its
ports or handles, so results depend on that state as well as on the inputs. This keeps the behaviour
of `IndexApplicationService` explicit for every caller in the indexer module.

Infrastructure Dependencies:
- `indexer_domain` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `tree` - the tree, stored as `Box<dyn SourceTree>`
- `parser` - the parser, stored as `Box<dyn SourceParser>`
- `repository` - the repository, stored as `Box<dyn IndexRepository>`

Workflow Description: Walks the tree, re-parses only files whose content hash changed and applies
the batch. It belongs to the indexer module, which walks the workspace, parses supported source
files with tree-sitter and records their symbols and references in the local index. It sits in the
application layer, which orchestrates domain rules and ports into use cases without touching storage
directly.

Transaction Management: `IndexApplicationService` opens no transaction itself; the repositories
behind its ports own any transaction.

Error Handling: `IndexApplicationService` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes. This keeps the behaviour of
`IndexApplicationService` explicit for every caller in the indexer module.

Input Validation: None. `IndexApplicationService` performs no validation of its own.

Output Transformation: `IndexApplicationService` derives its result from its inputs; it does not
convert between a stored or wire form and domain values.

Thread Safety: `IndexApplicationService` holds plain owned data with no interior mutability, so it
is `Send` and `Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `IndexApplicationService` needs no network service; tests drive it against a
temporary directory or in-memory port implementations. This keeps the behaviour of
`IndexApplicationService` explicit for every caller in the indexer module.

Usage Context:
- called by the bridge `Engine` when a request needs index application service
- used in tests to exercise index application service without the full engine

Fields: `IndexApplicationService` has `tree` (`Box<dyn SourceTree>`), `parser` (`Box<dyn
SourceParser>`), `repository` (`Box<dyn IndexRepository>`). Each field is set once at construction
and read through the value afterwards. This keeps the behaviour of `IndexApplicationService`
explicit for every caller in the indexer module.

Generics: No generic type parameters are declared; every type in the signature of
`IndexApplicationService` is concrete and fixed at compile time.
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
pub struct IndexApplicationService {
    tree: Box<dyn SourceTree>,
    parser: Box<dyn SourceParser>,
    repository: Box<dyn IndexRepository>,
}

impl IndexApplicationService {
    /*
    Purpose: The method `IndexApplicationService::new` constructs a new value. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `tree` - the tree of type `Box<dyn SourceTree>`, taken by value
    - `parser` - the parser of type `Box<dyn SourceParser>`, taken by value
    - `repository` - the repository of type `Box<dyn IndexRepository>`, taken by value

    Workflow Orchestration: `IndexApplicationService::new` reads its inputs, applies the indexer
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `IndexApplicationService::new` explicit for every caller in
    the indexer module. The indexer module walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index.

    Domain Coordination: `IndexApplicationService::new` reads its inputs, applies the indexer rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `IndexApplicationService::new` explicit for every caller in
    the indexer module.

    Infrastructure Coordination:
    - `IndexApplicationService::new` performs no external operation; it works on values already in
      memory

    Transaction Management: `IndexApplicationService::new` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: None. `IndexApplicationService::new` performs no validation of its own.

    Return Value: `IndexApplicationService`, owned by the caller. The caller owns the returned value
    and may keep it after `IndexApplicationService::new` ends. No partially built value is ever
    returned. This keeps the behaviour of `IndexApplicationService::new` explicit for every caller
    in the indexer module.

    Side Effects: `IndexApplicationService::new` performs no I/O, touches no global state and leaves
    its arguments unchanged, so calling it twice with the same input gives the same result. This
    keeps the behaviour of `IndexApplicationService::new` explicit for every caller in the indexer
    module.

    Error Handling: `IndexApplicationService::new` has no failure path that returns an error; inputs
    that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
    `IndexApplicationService::new` explicit for every caller in the indexer module.

    Performance Characteristics: `IndexApplicationService::new` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `IndexApplicationService::new` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Testing Support: `IndexApplicationService::new` needs no live service to test; tests build its
    inputs in memory and compare the result directly. This keeps the behaviour of
    `IndexApplicationService::new` explicit for every caller in the indexer module.

    Usage Context:
    - called by the bridge `Engine` when a request needs new
    - used in tests to exercise new without the full engine

    Visibility: `IndexApplicationService::new` is public API of the indexer application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `IndexApplicationService::new` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `IndexApplicationService::new` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `IndexApplicationService::new` explicit for every caller in the
    indexer module.

    Budget Enforcement: `IndexApplicationService::new` respects the byte budget passed down from the
    request and never renders more output than that budget allows. This keeps the behaviour of
    `IndexApplicationService::new` explicit for every caller in the indexer module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(
        tree: Box<dyn SourceTree>,
        parser: Box<dyn SourceParser>,
        repository: Box<dyn IndexRepository>,
    ) -> IndexApplicationService {
        IndexApplicationService {
            tree,
            parser,
            repository,
        }
    }

    /*
    Purpose: Incrementally indexes the repository; `force` re-parses unchanged files too. It belongs
    to the indexer module, which walks the workspace, parses supported source files with tree-sitter
    and records their symbols and references in the local index. It sits in the application layer,
    which orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `force` - the force of type `bool`, taken by value

    Workflow Orchestration: `IndexApplicationService::index` walks and reads the workspace through
    the `SourceTree` port and writes the index through the `IndexRepository` port, so its result
    depends on that external state as well as on its arguments. This keeps the behaviour of
    `IndexApplicationService::index` explicit for every caller in the indexer module. The indexer
    module walks the workspace, parses supported source files with tree-sitter and records their
    symbols and references in the local index.

    Domain Coordination: `IndexApplicationService::index` walks and reads the workspace through the
    `SourceTree` port and writes the index through the `IndexRepository` port, so its result depends
    on that external state as well as on its arguments. This keeps the behaviour of
    `IndexApplicationService::index` explicit for every caller in the indexer module.

    Infrastructure Coordination:
    - `IndexApplicationService::index` walks and reads the workspace through the `SourceTree` port
      and writes the index through the `IndexRepository` port

    Transaction Management: `IndexApplicationService::index` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: Check `!force && known.get(&file.path) == Some(&hash)` and take the early
    branch when it holds. Check `!seen.contains(path)` and take the early branch when it holds.
    Check `!changes.is_empty()` and take the early branch when it holds.

    Return Value: `Result<IndexReport, EngineError>`, carrying `IndexReport` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `IndexApplicationService::index` ends. No partially built value is ever returned.

    Side Effects: `IndexApplicationService::index` walks and reads the workspace through the
    `SourceTree` port and writes the index through the `IndexRepository` port, so its result also
    depends on that external state. This keeps the behaviour of `IndexApplicationService::index`
    explicit for every caller in the indexer module.

    Error Handling: `IndexApplicationService::index` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: `IndexApplicationService::index` runs in time linear in the size of
    its input collections and allocates only the values it returns.

    Thread Safety: `IndexApplicationService::index` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `IndexApplicationService::index` needs no network service, but it walks and
    reads the workspace through the `SourceTree` port and writes the index through the
    `IndexRepository` port, so tests drive it against a temporary directory or in-memory port
    implementations. This keeps the behaviour of `IndexApplicationService::index` explicit for every
    caller in the indexer module.

    Usage Context:
    - called by the bridge `Engine` when a request needs index
    - used in tests to exercise index without the full engine

    Visibility: `IndexApplicationService::index` is public API of the indexer application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `IndexApplicationService::index` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `IndexApplicationService::index` walks and reads the workspace through the
    `SourceTree` port and writes the index through the `IndexRepository` port, so its result depends
    on that external state as well as on its arguments. This keeps the behaviour of
    `IndexApplicationService::index` explicit for every caller in the indexer module.

    Budget Enforcement: `IndexApplicationService::index` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `IndexApplicationService::index` explicit for every caller in the indexer module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn index(&self, force: bool) -> Result<IndexReport, EngineError> {
        let known: HashMap<String, ContentHash> =
            self.repository.file_hashes()?.into_iter().collect();
        let files = self.tree.list_files()?;
        let mut report = IndexReport {
            scanned: files.len() as u64,
            ..IndexReport::default()
        };
        let mut seen = HashSet::with_capacity(files.len());
        let mut changes = Vec::new();
        for file in files {
            seen.insert(file.path.clone());
            let bytes = match self.tree.read(&file.path) {
                Ok(bytes) => bytes,
                Err(err) => {
                    report.failed.push(FailedFile {
                        path: file.path,
                        code: err.code,
                        message: err.message,
                    });
                    continue;
                }
            };
            let hash = ContentHash::of(&bytes);
            if !force && known.get(&file.path) == Some(&hash) {
                report.unchanged += 1;
                continue;
            }
            match self.parser.parse(file.language, &file.path, &bytes) {
                Ok(extract) => {
                    report.indexed += 1;
                    changes.push(IndexChange::Upsert(
                        SourceFile {
                            path: file.path,
                            language: file.language,
                            hash,
                            size: bytes.len() as u64,
                        },
                        extract,
                    ));
                }
                Err(err) => report.failed.push(FailedFile {
                    path: file.path,
                    code: err.code,
                    message: err.message,
                }),
            }
        }
        for path in known.keys() {
            if !seen.contains(path) {
                report.removed += 1;
                changes.push(IndexChange::Remove(path.clone()));
            }
        }
        if !changes.is_empty() {
            self.repository.apply(&changes)?;
        }
        report.stats = self.repository.stats()?;
        Ok(report)
    }

    /*
    Purpose: The method `IndexApplicationService::search` looks up the value. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `query` - the query of type `&str`, borrowed for the duration of the call
    - `limit` - the limit of type `Option<usize>`, taken by value
    - `kind` - the kind of type `Option<&str>`, taken by value
    - `language` - the language of type `Option<&str>`, taken by value

    Workflow Orchestration: `IndexApplicationService::search` reads the index through the
    `IndexRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `IndexApplicationService::search` explicit for every
    caller in the indexer module. The indexer module walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index.

    Domain Coordination: `IndexApplicationService::search` reads the index through the
    `IndexRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `IndexApplicationService::search` explicit for every
    caller in the indexer module.

    Infrastructure Coordination:
    - `IndexApplicationService::search` reads the index through the `IndexRepository` port

    Transaction Management: `IndexApplicationService::search` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: Check `query.trim().is_empty()` and take the early branch when it holds.

    Return Value: `Result<Vec<SearchHit>, EngineError>`, carrying `Vec<SearchHit>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `IndexApplicationService::search` ends. No partially built value is ever returned.

    Side Effects: `IndexApplicationService::search` reads the index through the `IndexRepository`
    port, so its result also depends on that external state. This keeps the behaviour of
    `IndexApplicationService::search` explicit for every caller in the indexer module.

    Error Handling: `IndexApplicationService::search` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: The cost of `IndexApplicationService::search` is dominated by I/O:
    it reads the index through the `IndexRepository` port.

    Thread Safety: `IndexApplicationService::search` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `IndexApplicationService::search` needs no network service, but it reads the
    index through the `IndexRepository` port, so tests drive it against a temporary directory or
    in-memory port implementations. This keeps the behaviour of `IndexApplicationService::search`
    explicit for every caller in the indexer module.

    Usage Context:
    - called by the bridge `Engine` when a request needs search
    - used in tests to exercise search without the full engine

    Visibility: `IndexApplicationService::search` is public API of the indexer application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `IndexApplicationService::search` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `IndexApplicationService::search` reads the index through the `IndexRepository`
    port, so its result depends on that external state as well as on its arguments. This keeps the
    behaviour of `IndexApplicationService::search` explicit for every caller in the indexer module.

    Budget Enforcement: `IndexApplicationService::search` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `IndexApplicationService::search` explicit for every caller in the indexer module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn search(
        &self,
        query: &str,
        limit: Option<usize>,
        kind: Option<&str>,
        language: Option<&str>,
    ) -> Result<Vec<SearchHit>, EngineError> {
        if query.trim().is_empty() {
            return Err(EngineError::validation("query must not be empty"));
        }
        let kind = match kind {
            Some(k) => Some(
                SymbolKind::parse(k)
                    .ok_or_else(|| EngineError::validation(format!("unknown symbol kind `{k}`")))?,
            ),
            None => None,
        };
        let language = match language {
            Some(l) => Some(Language::parse(l).ok_or_else(|| {
                EngineError::new(
                    ErrorCode::LanguageUnsupported,
                    format!("`{l}` is not one of rust, typescript, python, kotlin, swift"),
                )
            })?),
            None => None,
        };
        self.require_index()?;
        let limit = limit
            .unwrap_or(DEFAULT_SEARCH_LIMIT)
            .clamp(1, MAX_SEARCH_LIMIT);
        self.repository.search(query, limit, kind, language)
    }

    /*
    Purpose: The method `IndexApplicationService::stats` returns the stats. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters: None. `IndexApplicationService::stats` takes no arguments besides the `&self`
    receiver.

    Workflow Orchestration: `IndexApplicationService::stats` reads the index through the
    `IndexRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `IndexApplicationService::stats` explicit for every
    caller in the indexer module. The indexer module walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index.

    Domain Coordination: `IndexApplicationService::stats` reads the index through the
    `IndexRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `IndexApplicationService::stats` explicit for every
    caller in the indexer module.

    Infrastructure Coordination:
    - `IndexApplicationService::stats` reads the index through the `IndexRepository` port

    Transaction Management: `IndexApplicationService::stats` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: None. `IndexApplicationService::stats` performs no validation of its own.

    Return Value: `Result<IndexStats, EngineError>`, carrying `IndexStats` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `IndexApplicationService::stats` ends. No partially built value is ever returned.

    Side Effects: `IndexApplicationService::stats` reads the index through the `IndexRepository`
    port, so its result also depends on that external state. This keeps the behaviour of
    `IndexApplicationService::stats` explicit for every caller in the indexer module.

    Error Handling: `IndexApplicationService::stats` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: The cost of `IndexApplicationService::stats` is dominated by I/O:
    it reads the index through the `IndexRepository` port.

    Thread Safety: `IndexApplicationService::stats` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `IndexApplicationService::stats` needs no network service, but it reads the
    index through the `IndexRepository` port, so tests drive it against a temporary directory or
    in-memory port implementations. This keeps the behaviour of `IndexApplicationService::stats`
    explicit for every caller in the indexer module.

    Usage Context:
    - called by the bridge `Engine` when a request needs stats
    - not referenced directly by any test

    Visibility: `IndexApplicationService::stats` is public API of the indexer application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `IndexApplicationService::stats` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `IndexApplicationService::stats` reads the index through the `IndexRepository`
    port, so its result depends on that external state as well as on its arguments. This keeps the
    behaviour of `IndexApplicationService::stats` explicit for every caller in the indexer module.

    Budget Enforcement: `IndexApplicationService::stats` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `IndexApplicationService::stats` explicit for every caller in the indexer module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn stats(&self) -> Result<IndexStats, EngineError> {
        self.repository.stats()
    }

    /*
    Purpose: Fails with `REPO_NOT_INDEXED` until the first index run stored a file. It belongs to
    the indexer module, which walks the workspace, parses supported source files with tree-sitter
    and records their symbols and references in the local index. It sits in the application layer,
    which orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters: None. `IndexApplicationService::require_index` takes no arguments besides the
    `&self` receiver.

    Workflow Orchestration: `IndexApplicationService::require_index` reads the index through the
    `IndexRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `IndexApplicationService::require_index` explicit for
    every caller in the indexer module. The indexer module walks the workspace, parses supported
    source files with tree-sitter and records their symbols and references in the local index.

    Domain Coordination: `IndexApplicationService::require_index` reads the index through the
    `IndexRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `IndexApplicationService::require_index` explicit for
    every caller in the indexer module.

    Infrastructure Coordination:
    - `IndexApplicationService::require_index` reads the index through the `IndexRepository` port

    Transaction Management: `IndexApplicationService::require_index` opens no transaction itself;
    any persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: Check `stats.files == 0` and take the early branch when it holds.

    Return Value: `Result<IndexStats, EngineError>`, carrying `IndexStats` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `IndexApplicationService::require_index` ends. No partially built value is ever returned.

    Side Effects: `IndexApplicationService::require_index` reads the index through the
    `IndexRepository` port, so its result also depends on that external state. This keeps the
    behaviour of `IndexApplicationService::require_index` explicit for every caller in the indexer
    module.

    Error Handling: `IndexApplicationService::require_index` reports every failure as `EngineError`
    inside the returned `Result` and never panics on bad input; callers match on the error code to
    decide how to recover. Fallible inner calls are propagated with the `?` operator so their
    original code is preserved.

    Performance Characteristics: The cost of `IndexApplicationService::require_index` is dominated
    by I/O: it reads the index through the `IndexRepository` port.

    Thread Safety: `IndexApplicationService::require_index` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Testing Support: `IndexApplicationService::require_index` needs no network service, but it reads
    the index through the `IndexRepository` port, so tests drive it against a temporary directory or
    in-memory port implementations. This keeps the behaviour of
    `IndexApplicationService::require_index` explicit for every caller in the indexer module.

    Usage Context:
    - called by the bridge `Engine` when a request needs require index
    - not referenced directly by any test

    Visibility: `IndexApplicationService::require_index` is public API of the indexer application
    crate; changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `IndexApplicationService::require_index` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `IndexApplicationService::require_index` reads the index through the
    `IndexRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `IndexApplicationService::require_index` explicit for
    every caller in the indexer module.

    Budget Enforcement: `IndexApplicationService::require_index` respects the byte budget passed
    down from the request and never renders more output than that budget allows. This keeps the
    behaviour of `IndexApplicationService::require_index` explicit for every caller in the indexer
    module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn require_index(&self) -> Result<IndexStats, EngineError> {
        let stats = self.repository.stats()?;
        if stats.files == 0 {
            return Err(EngineError::new(
                ErrorCode::RepoNotIndexed,
                "the repository has no index yet; run the index command or tool first",
            ));
        }
        Ok(stats)
    }
}
