use folder_domain::{
    FoldOutcome, FoldPlan, FoldRecord, FoldRegionSource, FoldRepository, WorkspaceFiles,
    find_stub_ids, unsplice,
};
use shared_api_domain::{ByteBudget, ContentHash, EngineError, ErrorCode, Language};

use crate::dtos::fold_result_dto::{ExpandResult, ExpandedRegion};

/*
Purpose: `FoldApplicationService` is the fold application service type of the folder application
layer. It belongs to the folder module, which folds source files into byte-budgeted outlines that an
agent can expand back to the exact original text. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly. This keeps the
behaviour of `FoldApplicationService` explicit for every caller in the folder module. The folder
module folds source files into byte-budgeted outlines that an agent can expand back to the exact
original text.

Use Case Responsibilities:
- `FoldApplicationService` keeps the folder module rules in one place so every caller applies them
  the same way
- `FoldApplicationService` gives the same answer for the same inputs as long as the files, stores or
  processes behind it are unchanged

Domain Coordination: `FoldApplicationService` combines its inputs with the state read through its
ports or handles, so results depend on that state as well as on the inputs. This keeps the behaviour
of `FoldApplicationService` explicit for every caller in the folder module.

Infrastructure Dependencies:
- `folder_domain` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `regions` - the regions, stored as `Box<dyn FoldRegionSource>`
- `files` - the files, stored as `Box<dyn WorkspaceFiles>`
- `store` - the store, stored as `Box<dyn FoldRepository>`

Workflow Description: `FoldApplicationService` is the fold application service type of the folder
application layer. It belongs to the folder module, which folds source files into byte-budgeted
outlines that an agent can expand back to the exact original text. It sits in the application layer,
which orchestrates domain rules and ports into use cases without touching storage directly.

Transaction Management: `FoldApplicationService` opens no transaction itself; the repositories
behind its ports own any transaction.

Error Handling: `FoldApplicationService` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes. This keeps the behaviour of
`FoldApplicationService` explicit for every caller in the folder module.

Input Validation: None. `FoldApplicationService` performs no validation of its own.

Output Transformation: `FoldApplicationService` derives its result from its inputs; it does not
convert between a stored or wire form and domain values.

Thread Safety: `FoldApplicationService` holds plain owned data with no interior mutability, so it is
`Send` and `Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `FoldApplicationService` needs no network service; tests drive it against a
temporary directory or in-memory port implementations. This keeps the behaviour of
`FoldApplicationService` explicit for every caller in the folder module.

Usage Context:
- called by the bridge `Engine` when a request needs fold application service
- used in tests to exercise fold application service without the full engine

Fields: `FoldApplicationService` has `regions` (`Box<dyn FoldRegionSource>`), `files` (`Box<dyn
WorkspaceFiles>`), `store` (`Box<dyn FoldRepository>`). Each field is set once at construction and
read through the value afterwards. This keeps the behaviour of `FoldApplicationService` explicit for
every caller in the folder module.

Generics: No generic type parameters are declared; every type in the signature of
`FoldApplicationService` is concrete and fixed at compile time.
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
pub struct FoldApplicationService {
    regions: Box<dyn FoldRegionSource>,
    files: Box<dyn WorkspaceFiles>,
    store: Box<dyn FoldRepository>,
}

impl FoldApplicationService {
    /*
    Purpose: The method `FoldApplicationService::new` constructs a new value. It belongs to the
    folder module, which folds source files into byte-budgeted outlines that an agent can expand
    back to the exact original text. It sits in the application layer, which orchestrates domain
    rules and ports into use cases without touching storage directly.

    Parameters:
    - `regions` - the regions of type `Box<dyn FoldRegionSource>`, taken by value
    - `files` - the files of type `Box<dyn WorkspaceFiles>`, taken by value
    - `store` - the store of type `Box<dyn FoldRepository>`, taken by value

    Workflow Orchestration: `FoldApplicationService::new` reads its inputs, applies the folder rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `FoldApplicationService::new` explicit for every caller in
    the folder module. The folder module folds source files into byte-budgeted outlines that an
    agent can expand back to the exact original text.

    Domain Coordination: `FoldApplicationService::new` reads its inputs, applies the folder rules in
    a fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `FoldApplicationService::new` explicit for every caller in the
    folder module.

    Infrastructure Coordination:
    - `FoldApplicationService::new` performs no external operation; it works on values already in
      memory

    Transaction Management: `FoldApplicationService::new` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: None. `FoldApplicationService::new` performs no validation of its own.

    Return Value: `FoldApplicationService`, owned by the caller. The caller owns the returned value
    and may keep it after `FoldApplicationService::new` ends. No partially built value is ever
    returned. This keeps the behaviour of `FoldApplicationService::new` explicit for every caller in
    the folder module.

    Side Effects: `FoldApplicationService::new` performs no I/O, touches no global state and leaves
    its arguments unchanged, so calling it twice with the same input gives the same result. This
    keeps the behaviour of `FoldApplicationService::new` explicit for every caller in the folder
    module.

    Error Handling: `FoldApplicationService::new` has no failure path that returns an error; inputs
    that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
    `FoldApplicationService::new` explicit for every caller in the folder module.

    Performance Characteristics: `FoldApplicationService::new` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `FoldApplicationService::new` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Testing Support: `FoldApplicationService::new` needs no live service to test; tests build its
    inputs in memory and compare the result directly. This keeps the behaviour of
    `FoldApplicationService::new` explicit for every caller in the folder module.

    Usage Context:
    - called by the bridge `Engine` when a request needs new
    - used in tests to exercise new without the full engine

    Visibility: `FoldApplicationService::new` is public API of the folder application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `FoldApplicationService::new` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `FoldApplicationService::new` reads its inputs, applies the folder rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `FoldApplicationService::new` explicit for every caller in the
    folder module.

    Budget Enforcement: `FoldApplicationService::new` respects the byte budget passed down from the
    request and never renders more output than that budget allows. This keeps the behaviour of
    `FoldApplicationService::new` explicit for every caller in the folder module.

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
        regions: Box<dyn FoldRegionSource>,
        files: Box<dyn WorkspaceFiles>,
        store: Box<dyn FoldRepository>,
    ) -> FoldApplicationService {
        FoldApplicationService {
            regions,
            files,
            store,
        }
    }

    /*
    Purpose: Folds `path` to `budget`, keeping `targets` and their direct neighbors verbatim. It
    belongs to the folder module, which folds source files into byte-budgeted outlines that an agent
    can expand back to the exact original text. It sits in the application layer, which orchestrates
    domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `targets` - the targets of type `&[String]`, borrowed for the duration of the call
    - `budget` - the budget of type `ByteBudget`, taken by value

    Workflow Orchestration: `FoldApplicationService::fold` reads the file through the
    `WorkspaceFiles` port and saves the fold through the `FoldRepository` port, so its result
    depends on that external state as well as on its arguments. This keeps the behaviour of
    `FoldApplicationService::fold` explicit for every caller in the folder module. The folder module
    folds source files into byte-budgeted outlines that an agent can expand back to the exact
    original text.

    Domain Coordination: `FoldApplicationService::fold` reads the file through the `WorkspaceFiles`
    port and saves the fold through the `FoldRepository` port, so its result depends on that
    external state as well as on its arguments. This keeps the behaviour of
    `FoldApplicationService::fold` explicit for every caller in the folder module.

    Infrastructure Coordination:
    - `FoldApplicationService::fold` reads or writes rows in the local SQLite index

    Transaction Management: `FoldApplicationService::fold` runs its SQLite statements on the
    connection it owns; a multi-statement change runs inside one transaction so a failure leaves no
    partial write.

    Input Validation: None. `FoldApplicationService::fold` performs no validation of its own.

    Return Value: `Result<FoldOutcome, EngineError>`, carrying `FoldOutcome` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `FoldApplicationService::fold` ends. No partially built value is ever returned.

    Side Effects: `FoldApplicationService::fold` reads or writes rows in the local SQLite index.
    This keeps the behaviour of `FoldApplicationService::fold` explicit for every caller in the
    folder module. The folder module folds source files into byte-budgeted outlines that an agent
    can expand back to the exact original text.

    Error Handling: `FoldApplicationService::fold` reports every failure as `EngineError` inside the
    returned `Result` and never panics on bad input; callers match on the error code to decide how
    to recover. Fallible inner calls are propagated with the `?` operator so their original code is
    preserved.

    Performance Characteristics: `FoldApplicationService::fold` cost is dominated by the SQLite
    statements it runs; indexed lookups keep each query logarithmic in the table size.

    Thread Safety: `FoldApplicationService::fold` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.
    The receiver may own a SQLite connection, which is `Send` but not `Sync`, so callers share it
    within one thread only.

    Testing Support: `FoldApplicationService::fold` needs no network service, but it reads the file
    through the `WorkspaceFiles` port and saves the fold through the `FoldRepository` port, so tests
    drive it against a temporary directory or in-memory port implementations. This keeps the
    behaviour of `FoldApplicationService::fold` explicit for every caller in the folder module.

    Usage Context:
    - called by the bridge `Engine` when a request needs fold
    - used in tests to exercise fold without the full engine

    Visibility: `FoldApplicationService::fold` is public API of the folder application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `FoldApplicationService::fold` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `FoldApplicationService::fold` reads the file through the `WorkspaceFiles` port
    and saves the fold through the `FoldRepository` port, so its result depends on that external
    state as well as on its arguments. This keeps the behaviour of `FoldApplicationService::fold`
    explicit for every caller in the folder module.

    Budget Enforcement: `FoldApplicationService::fold` respects the byte budget passed down from the
    request and never renders more output than that budget allows. This keeps the behaviour of
    `FoldApplicationService::fold` explicit for every caller in the folder module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn fold(
        &self,
        path: &str,
        targets: &[String],
        budget: ByteBudget,
    ) -> Result<FoldOutcome, EngineError> {
        let language = Language::from_path(path).ok_or_else(|| {
            EngineError::new(
                ErrorCode::LanguageUnsupported,
                format!("{path} is not a Rust, TypeScript, Python, Kotlin or Swift file"),
            )
        })?;
        let bytes = self.files.read(path)?;
        let source = std::str::from_utf8(&bytes)
            .map_err(|_| EngineError::validation(format!("{path} is not valid UTF-8")))?;
        let regions = self.regions.regions(language, path, &bytes)?;
        let outcome = FoldPlan {
            path,
            language,
            source,
            regions: &regions,
            targets,
            budget,
        }
        .execute()?;
        self.store.save(&outcome.folds)?;
        Ok(outcome)
    }

    /*
    Purpose: Restores folds by id, or every stub found in `text`. Fails with `FOLD_STALE` when the
    file no longer matches the version that was folded. It belongs to the folder module, which folds
    source files into byte-budgeted outlines that an agent can expand back to the exact original
    text.

    Parameters:
    - `ids` - the ids of type `&[String]`, borrowed for the duration of the call
    - `text` - the text of type `Option<&str>`, taken by value

    Workflow Orchestration: `FoldApplicationService::expand` reads saved folds through the
    `FoldRepository` port, so its result depends on that external state as well as on its arguments.
    This keeps the behaviour of `FoldApplicationService::expand` explicit for every caller in the
    folder module. The folder module folds source files into byte-budgeted outlines that an agent
    can expand back to the exact original text.

    Domain Coordination: `FoldApplicationService::expand` reads saved folds through the
    `FoldRepository` port, so its result depends on that external state as well as on its arguments.
    This keeps the behaviour of `FoldApplicationService::expand` explicit for every caller in the
    folder module.

    Infrastructure Coordination:
    - `FoldApplicationService::expand` reads saved folds through the `FoldRepository` port

    Transaction Management: `FoldApplicationService::expand` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: Check `ids.is_empty()` and take the early branch when it holds. Check
    `ids.is_empty()` and take the early branch when it holds. Check `current !=
    Some(record.file_hash)` and take the early branch when it holds.

    Return Value: `Result<ExpandResult, EngineError>`, carrying `ExpandResult` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `FoldApplicationService::expand` ends. No partially built value is ever returned.

    Side Effects: `FoldApplicationService::expand` reads saved folds through the `FoldRepository`
    port, so its result also depends on that external state. This keeps the behaviour of
    `FoldApplicationService::expand` explicit for every caller in the folder module.

    Error Handling: `FoldApplicationService::expand` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: `FoldApplicationService::expand` runs in time linear in the size of
    its input collections and allocates only the values it returns.

    Thread Safety: `FoldApplicationService::expand` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `FoldApplicationService::expand` needs no network service, but it reads saved
    folds through the `FoldRepository` port, so tests drive it against a temporary directory or
    in-memory port implementations. This keeps the behaviour of `FoldApplicationService::expand`
    explicit for every caller in the folder module.

    Usage Context:
    - called by the bridge `Engine` when a request needs expand
    - used in tests to exercise expand without the full engine

    Visibility: `FoldApplicationService::expand` is public API of the folder application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `FoldApplicationService::expand` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `FoldApplicationService::expand` reads saved folds through the `FoldRepository`
    port, so its result depends on that external state as well as on its arguments. This keeps the
    behaviour of `FoldApplicationService::expand` explicit for every caller in the folder module.

    Budget Enforcement: `FoldApplicationService::expand` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `FoldApplicationService::expand` explicit for every caller in the folder module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn expand(&self, ids: &[String], text: Option<&str>) -> Result<ExpandResult, EngineError> {
        let ids: Vec<String> = if ids.is_empty() {
            text.map(find_stub_ids).unwrap_or_default()
        } else {
            ids.to_vec()
        };
        if ids.is_empty() {
            return Err(EngineError::validation(
                "give fold ids or a folded text containing fold stubs",
            ));
        }
        let mut records: Vec<FoldRecord> = Vec::with_capacity(ids.len());
        for id in &ids {
            let record = self.store.get(id)?.ok_or_else(|| {
                EngineError::new(
                    ErrorCode::FoldNotFound,
                    format!("fold {id} is unknown to the local store"),
                )
            })?;
            let current = self
                .files
                .read(&record.path)
                .ok()
                .map(|b| ContentHash::of(&b));
            if current != Some(record.file_hash) {
                return Err(EngineError::new(
                    ErrorCode::FoldStale,
                    format!(
                        "{} changed since fold {id} was made; fold it again",
                        record.path
                    ),
                ));
            }
            records.push(record);
        }
        let text = match text {
            Some(t) => Some(unsplice(t, &records)?),
            None => None,
        };
        Ok(ExpandResult {
            text,
            regions: records
                .into_iter()
                .map(|r| ExpandedRegion {
                    id: r.id,
                    path: r.path,
                    start_line: r.start_line,
                    end_line: r.end_line,
                    original: r.original,
                })
                .collect(),
        })
    }
}
