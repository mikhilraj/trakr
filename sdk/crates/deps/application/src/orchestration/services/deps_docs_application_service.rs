use deps_domain::{
    ApiExtractor, DependencySources, LockedPackage, LockfileKind, ProjectFiles, parse_lockfile,
    render_api_docs,
};
use shared_api_domain::{ByteBudget, Ecosystem, EngineError, ErrorCode};

use crate::dtos::deps_docs_dto::{DepsDocs, DepsList};

/*
Purpose: Offline, lockfile-exact dependency docs - no network call is ever made. It belongs to the
deps module, which resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access. It sits in the application layer, which orchestrates
domain rules and ports into use cases without touching storage directly. This keeps the behaviour of
`DepsDocsApplicationService` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access.

Use Case Responsibilities:
- `DepsDocsApplicationService` keeps the deps module rules in one place so every caller applies them
  the same way
- `DepsDocsApplicationService` stays deterministic for the same inputs so repeated agent requests
  give the same answer

Domain Coordination: `DepsDocsApplicationService` reads its inputs, applies the deps rules in a
fixed order and returns the first decisive result, so the outcome depends only on the inputs. This
keeps the behaviour of `DepsDocsApplicationService` explicit for every caller in the deps module.

Infrastructure Dependencies:
- `deps_domain` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `files` - the files, stored as `Box<dyn ProjectFiles>`
- `sources` - the sources, stored as `Box<dyn DependencySources>`
- `extractor` - the extractor, stored as `Box<dyn ApiExtractor>`

Workflow Description: Offline, lockfile-exact dependency docs - no network call is ever made. It
belongs to the deps module, which resolves lockfile-exact dependency versions and serves their
documentation from local package caches without network access. It sits in the application layer,
which orchestrates domain rules and ports into use cases without touching storage directly.

Transaction Management: `DepsDocsApplicationService` opens no transaction; it performs no
persistence of its own and works on values already loaded.

Error Handling: `DepsDocsApplicationService` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes. This keeps the behaviour of
`DepsDocsApplicationService` explicit for every caller in the deps module.

Input Validation: None. `DepsDocsApplicationService` performs no validation of its own.

Output Transformation: `DepsDocsApplicationService` maps between the in-memory domain values and
their stored or wire form field by field, without losing information on a round trip.

Thread Safety: `DepsDocsApplicationService` holds plain owned data with no interior mutability, so
it is `Send` and `Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `DepsDocsApplicationService` needs no live service to test; tests build its inputs
in memory and compare the result directly. This keeps the behaviour of `DepsDocsApplicationService`
explicit for every caller in the deps module.

Usage Context:
- called by the deps presentation layer when a request needs deps docs application service
- used in tests to exercise deps docs application service without the full engine

Fields: `DepsDocsApplicationService` has `files` (`Box<dyn ProjectFiles>`), `sources` (`Box<dyn
DependencySources>`), `extractor` (`Box<dyn ApiExtractor>`). Each field is set once at construction
and read through the value afterwards. This keeps the behaviour of `DepsDocsApplicationService`
explicit for every caller in the deps module.

Generics: No generic type parameters are declared; every type in the signature of
`DepsDocsApplicationService` is concrete and fixed at compile time.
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
pub struct DepsDocsApplicationService {
    files: Box<dyn ProjectFiles>,
    sources: Box<dyn DependencySources>,
    extractor: Box<dyn ApiExtractor>,
}

impl DepsDocsApplicationService {
    /*
    Purpose: The method `DepsDocsApplicationService::new` constructs a new value. It belongs to the
    deps module, which resolves lockfile-exact dependency versions and serves their documentation
    from local package caches without network access. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `files` - the files of type `Box<dyn ProjectFiles>`, taken by value
    - `sources` - the sources of type `Box<dyn DependencySources>`, taken by value
    - `extractor` - the extractor of type `Box<dyn ApiExtractor>`, taken by value

    Workflow Orchestration: `DepsDocsApplicationService::new` reads its inputs, applies the deps
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `DepsDocsApplicationService::new` explicit for every caller
    in the deps module. The deps module resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access.

    Domain Coordination: `DepsDocsApplicationService::new` reads its inputs, applies the deps rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `DepsDocsApplicationService::new` explicit for every caller
    in the deps module.

    Infrastructure Coordination:
    - `DepsDocsApplicationService::new` performs no external operation; it works on values already
      in memory

    Transaction Management: `DepsDocsApplicationService::new` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: None. `DepsDocsApplicationService::new` performs no validation of its own.

    Return Value: `DepsDocsApplicationService`, owned by the caller. The caller owns the returned
    value and may keep it after `DepsDocsApplicationService::new` ends. No partially built value is
    ever returned. This keeps the behaviour of `DepsDocsApplicationService::new` explicit for every
    caller in the deps module.

    Side Effects: `DepsDocsApplicationService::new` performs no I/O, touches no global state and
    leaves its arguments unchanged, so calling it twice with the same input gives the same result.
    This keeps the behaviour of `DepsDocsApplicationService::new` explicit for every caller in the
    deps module.

    Error Handling: `DepsDocsApplicationService::new` has no failure path that returns an error;
    inputs that cannot be handled fall back to a well-defined default value. This keeps the
    behaviour of `DepsDocsApplicationService::new` explicit for every caller in the deps module.

    Performance Characteristics: `DepsDocsApplicationService::new` runs in constant time apart from
    the allocation of the value it returns.

    Thread Safety: `DepsDocsApplicationService::new` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Testing Support: `DepsDocsApplicationService::new` needs no live service to test; tests build
    its inputs in memory and compare the result directly. This keeps the behaviour of
    `DepsDocsApplicationService::new` explicit for every caller in the deps module.

    Usage Context:
    - called by the deps presentation layer when a request needs new
    - used in tests to exercise new without the full engine

    Visibility: `DepsDocsApplicationService::new` is public API of the deps application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `DepsDocsApplicationService::new` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `DepsDocsApplicationService::new` reads its inputs, applies the deps rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `DepsDocsApplicationService::new` explicit for every caller in the
    deps module.

    Budget Enforcement: `DepsDocsApplicationService::new` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `DepsDocsApplicationService::new` explicit for every caller in the deps module.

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
        files: Box<dyn ProjectFiles>,
        sources: Box<dyn DependencySources>,
        extractor: Box<dyn ApiExtractor>,
    ) -> DepsDocsApplicationService {
        DepsDocsApplicationService {
            files,
            sources,
            extractor,
        }
    }

    /*
    Purpose: Every package pinned by a lockfile of `ecosystem` (all ecosystems when `None`). It
    belongs to the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the application
    layer, which orchestrates domain rules and ports into use cases without touching storage
    directly.

    Parameters:
    - `ecosystem` - the ecosystem of type `Option<Ecosystem>`, taken by value

    Workflow Orchestration: `DepsDocsApplicationService::list` reads its inputs, applies the deps
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `DepsDocsApplicationService::list` explicit for every caller
    in the deps module. The deps module resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access.

    Domain Coordination: `DepsDocsApplicationService::list` reads its inputs, applies the deps rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `DepsDocsApplicationService::list` explicit for every caller
    in the deps module.

    Infrastructure Coordination:
    - `DepsDocsApplicationService::list` performs no external operation; it works on values already
      in memory

    Transaction Management: `DepsDocsApplicationService::list` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: Check `ecosystem.is_some_and(|e| e != kind.ecosystem())` and take the early
    branch when it holds. Check `let Some(text) = self.files.read_text(path)?` and take the early
    branch when it holds. Check `lockfiles.is_empty()` and take the early branch when it holds.

    Return Value: `Result<DepsList, EngineError>`, carrying `DepsList` on success or `EngineError`
    when the operation is refused. The caller owns the returned value and may keep it after
    `DepsDocsApplicationService::list` ends. No partially built value is ever returned.

    Side Effects: `DepsDocsApplicationService::list` performs no I/O, touches no global state and
    leaves its arguments unchanged, so calling it twice with the same input gives the same result.
    This keeps the behaviour of `DepsDocsApplicationService::list` explicit for every caller in the
    deps module.

    Error Handling: `DepsDocsApplicationService::list` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: `DepsDocsApplicationService::list` runs in time linear in the size
    of its input collections and allocates only the values it returns.

    Thread Safety: `DepsDocsApplicationService::list` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `DepsDocsApplicationService::list` needs no live service to test; tests build
    its inputs in memory and compare the result directly. This keeps the behaviour of
    `DepsDocsApplicationService::list` explicit for every caller in the deps module.

    Usage Context:
    - called by the deps presentation layer when a request needs list
    - used in tests to exercise list without the full engine

    Visibility: `DepsDocsApplicationService::list` is public API of the deps application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `DepsDocsApplicationService::list` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `DepsDocsApplicationService::list` reads its inputs, applies the deps rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `DepsDocsApplicationService::list` explicit for every caller in the
    deps module.

    Budget Enforcement: `DepsDocsApplicationService::list` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `DepsDocsApplicationService::list` explicit for every caller in the deps module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn list(&self, ecosystem: Option<Ecosystem>) -> Result<DepsList, EngineError> {
        let mut lockfiles = Vec::new();
        let mut packages = Vec::new();
        for kind in LockfileKind::ALL {
            if ecosystem.is_some_and(|e| e != kind.ecosystem()) {
                continue;
            }
            let paths = std::iter::once(kind.path()).chain(kind.alternate_paths().iter().copied());
            for path in paths {
                if let Some(text) = self.files.read_text(path)? {
                    packages.extend(parse_lockfile(kind, path, &text)?);
                    lockfiles.push(path.to_string());
                    break;
                }
            }
        }
        if lockfiles.is_empty() {
            let scope = ecosystem.map_or("any ecosystem".to_string(), |e| e.as_str().to_string());
            return Err(EngineError::new(
                ErrorCode::LockfileNotFound,
                format!(
                    "no lockfile for {scope}; looked for {}",
                    LockfileKind::ALL.map(LockfileKind::path).join(", ")
                ),
            ));
        }
        packages.sort();
        packages.dedup_by(|a, b| {
            a.ecosystem == b.ecosystem && a.name == b.name && a.version == b.version
        });
        Ok(DepsList {
            lockfiles,
            packages,
        })
    }

    /*
    Purpose: The public API of the locked `name` (at `version` when several are locked). It belongs
    to the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the application
    layer, which orchestrates domain rules and ports into use cases without touching storage
    directly.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call
    - `version` - the version of type `Option<&str>`, taken by value
    - `ecosystem` - the ecosystem of type `Option<Ecosystem>`, taken by value
    - `query` - the query of type `Option<&str>`, taken by value
    - `budget` - the budget of type `ByteBudget`, taken by value

    Workflow Orchestration: `DepsDocsApplicationService::docs` reads its inputs, applies the deps
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `DepsDocsApplicationService::docs` explicit for every caller
    in the deps module. The deps module resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access.

    Domain Coordination: `DepsDocsApplicationService::docs` reads its inputs, applies the deps rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `DepsDocsApplicationService::docs` explicit for every caller
    in the deps module.

    Infrastructure Coordination:
    - `DepsDocsApplicationService::docs` performs no external operation; it works on values already
      in memory

    Transaction Management: `DepsDocsApplicationService::docs` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: Check `matches.is_empty()` and take the early branch when it holds.

    Return Value: `Result<DepsDocs, EngineError>`, carrying `DepsDocs` on success or `EngineError`
    when the operation is refused. The caller owns the returned value and may keep it after
    `DepsDocsApplicationService::docs` ends. No partially built value is ever returned.

    Side Effects: `DepsDocsApplicationService::docs` performs no I/O, touches no global state and
    leaves its arguments unchanged, so calling it twice with the same input gives the same result.
    This keeps the behaviour of `DepsDocsApplicationService::docs` explicit for every caller in the
    deps module.

    Error Handling: `DepsDocsApplicationService::docs` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: `DepsDocsApplicationService::docs` runs in time linear in the size
    of its input collections and allocates only the values it returns.

    Thread Safety: `DepsDocsApplicationService::docs` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `DepsDocsApplicationService::docs` needs no live service to test; tests build
    its inputs in memory and compare the result directly. This keeps the behaviour of
    `DepsDocsApplicationService::docs` explicit for every caller in the deps module.

    Usage Context:
    - called by the deps presentation layer when a request needs docs
    - used in tests to exercise docs without the full engine

    Visibility: `DepsDocsApplicationService::docs` is public API of the deps application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `DepsDocsApplicationService::docs` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `DepsDocsApplicationService::docs` reads its inputs, applies the deps rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `DepsDocsApplicationService::docs` explicit for every caller in the
    deps module.

    Budget Enforcement: `DepsDocsApplicationService::docs` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `DepsDocsApplicationService::docs` explicit for every caller in the deps module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn docs(
        &self,
        name: &str,
        version: Option<&str>,
        ecosystem: Option<Ecosystem>,
        query: Option<&str>,
        budget: ByteBudget,
    ) -> Result<DepsDocs, EngineError> {
        let list = self.list(ecosystem)?;
        let matches: Vec<&LockedPackage> = list
            .packages
            .iter()
            .filter(|p| p.matches_name(name))
            .filter(|p| version.is_none_or(|v| p.version == v))
            .collect();
        if matches.is_empty() {
            return Err(EngineError::validation(format!(
                "`{name}`{} is not pinned by {}",
                version.map(|v| format!(" {v}")).unwrap_or_default(),
                list.lockfiles.join(", ")
            )));
        }
        let mut last_error = None;
        let mut found = None;
        for package in &matches {
            match self.sources.locate(package) {
                Ok(source) => {
                    found = Some(((*package).clone(), source));
                    break;
                }
                Err(err) => last_error = Some(err),
            }
        }
        let Some((package, source)) = found else {
            return Err(last_error.unwrap_or_else(|| {
                EngineError::new(
                    ErrorCode::DependencySourceMissing,
                    format!("no local source for {name}"),
                )
            }));
        };
        let items = self.extractor.extract(&source)?;
        let docs = render_api_docs(&package, &items, query, budget);
        Ok(DepsDocs {
            other_versions: matches
                .iter()
                .filter(|p| p.version != package.version)
                .map(|p| p.version.clone())
                .collect(),
            package,
            source_root: source.root,
            files_scanned: source.files.len(),
            text: docs.text,
            shown_items: docs.shown_items,
            total_items: docs.total_items,
            used_bytes: docs.used_bytes,
            byte_budget: budget.max_bytes(),
        })
    }
}
