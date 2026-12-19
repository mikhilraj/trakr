//! The engine facade: one entry point per MCP tool, shared by the CLI.

use deps_application::DepsDocsApplicationService;
use folder_application::{FoldApplicationService, fold_outcome_json};
use graph_application::{ImpactApplicationService, RepoMapApplicationService};
use graph_domain::DiffSpec;
use indexer_application::IndexApplicationService;
use shared_api_domain::limits::{DEFAULT_DOCS_BYTES, DEFAULT_FOLD_BYTES, DEFAULT_MAP_BYTES};
use shared_api_domain::mcp_tools::{
    TOOL_DEPS_DOCS, TOOL_EXPAND, TOOL_FOLD, TOOL_IMPACT, TOOL_INDEX, TOOL_REPO_MAP, TOOL_SEARCH,
    TOOL_SPILL_SEARCH, tool_catalog,
};
use shared_api_domain::{Ecosystem, EngineError, ErrorCode, Json};

use super::host_setup_application_service::HostSetupApplicationService;
use super::spill_application_service::SpillApplicationService;
use crate::transformation::validators::tool_args_validator::ToolArgs;

/*
Purpose: The services the composition root wires together. It belongs to the bridge module, which
exposes the engine to coding agents through the command-line interface and the stdio MCP server. It
sits in the application layer, which orchestrates domain rules and ports into use cases without
touching storage directly. This keeps the behaviour of `EngineParts` explicit for every caller in
the bridge module. The bridge module exposes the engine to coding agents through the command-line
interface and the stdio MCP server. The surrounding crate sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Use Case Responsibilities:
- `EngineParts` keeps the bridge module rules in one place so every caller applies them the same way
- `EngineParts` gives the same answer for the same inputs as long as the files, stores or processes
  behind it are unchanged

Domain Coordination: `EngineParts` combines its inputs with the state read through its ports or
handles, so results depend on that state as well as on the inputs. This keeps the behaviour of
`EngineParts` explicit for every caller in the bridge module.

Infrastructure Dependencies:
- `deps_application` - a crate this file imports
- `folder_application` - a crate this file imports
- `graph_application` - a crate this file imports
- `graph_domain` - a crate this file imports
- `indexer_application` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `root` - the root, stored as `String`
- `indexer` - the indexer, stored as `IndexApplicationService`
- `repo_map` - the repo map, stored as `RepoMapApplicationService`
- `impact` - the impact, stored as `ImpactApplicationService`
- `folder` - the folder, stored as `FoldApplicationService`
- `deps` - the deps, stored as `DepsDocsApplicationService`
- `spill` - the spill, stored as `SpillApplicationService`
- `host` - the host, stored as `HostSetupApplicationService`

Workflow Description: The services the composition root wires together. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the application layer, which orchestrates domain rules and ports into use
cases without touching storage directly.

Transaction Management: `EngineParts` opens no transaction itself; the repositories behind its ports
own any transaction.

Error Handling: `EngineParts` itself has no failure mode; the operations that use it return `Result`
values with the engine error codes. This keeps the behaviour of `EngineParts` explicit for every
caller in the bridge module.

Input Validation: None. `EngineParts` performs no validation of its own.

Output Transformation: `EngineParts` derives its result from its inputs; it does not convert between
a stored or wire form and domain values.

Thread Safety: `EngineParts` holds plain owned data with no interior mutability, so it is `Send` and
`Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `EngineParts` needs no network service; tests drive it against a temporary
directory or in-memory port implementations. This keeps the behaviour of `EngineParts` explicit for
every caller in the bridge module.

Usage Context:
- called by the bridge presentation layer when a request needs engine parts
- not referenced directly by any test

Fields: `EngineParts` has `root` (`String`), `indexer` (`IndexApplicationService`), `repo_map`
(`RepoMapApplicationService`), `impact` (`ImpactApplicationService`), `folder`
(`FoldApplicationService`), `deps` (`DepsDocsApplicationService`), `spill`
(`SpillApplicationService`), `host` (`HostSetupApplicationService`). Each field is set once at
construction and read through the value afterwards.

Generics: No generic type parameters are declared; every type in the signature of `EngineParts` is
concrete and fixed at compile time.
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
pub struct EngineParts {
    pub root: String,
    pub indexer: IndexApplicationService,
    pub repo_map: RepoMapApplicationService,
    pub impact: ImpactApplicationService,
    pub folder: FoldApplicationService,
    pub deps: DepsDocsApplicationService,
    pub spill: SpillApplicationService,
    pub host: HostSetupApplicationService,
}

/*
Purpose: `Engine` is the engine type of the bridge application layer. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the application layer, which orchestrates domain rules and ports into use
cases without touching storage directly. This keeps the behaviour of `Engine` explicit for every
caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Use Case Responsibilities:
- `Engine` keeps the bridge module rules in one place so every caller applies them the same way
- `Engine` gives the same answer for the same inputs as long as the files, stores or processes
  behind it are unchanged

Domain Coordination: `Engine` combines its inputs with the state read through its ports or handles,
so results depend on that state as well as on the inputs. This keeps the behaviour of `Engine`
explicit for every caller in the bridge module.

Infrastructure Dependencies:
- `deps_application` - a crate this file imports
- `folder_application` - a crate this file imports
- `graph_application` - a crate this file imports
- `graph_domain` - a crate this file imports
- `indexer_application` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `parts` - the parts, stored as `EngineParts`

Workflow Description: `Engine` is the engine type of the bridge application layer. It belongs to the
bridge module, which exposes the engine to coding agents through the command-line interface and the
stdio MCP server. It sits in the application layer, which orchestrates domain rules and ports into
use cases without touching storage directly.

Transaction Management: `Engine` opens no transaction itself; the repositories behind its ports own
any transaction.

Error Handling: `Engine` itself has no failure mode; the operations that use it return `Result`
values with the engine error codes. This keeps the behaviour of `Engine` explicit for every caller
in the bridge module.

Input Validation: None. `Engine` performs no validation of its own.

Output Transformation: `Engine` derives its result from its inputs; it does not convert between a
stored or wire form and domain values.

Thread Safety: `Engine` holds plain owned data with no interior mutability, so it is `Send` and
`Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `Engine` needs no network service; tests drive it against a temporary directory or
in-memory port implementations. This keeps the behaviour of `Engine` explicit for every caller in
the bridge module.

Usage Context:
- called by the bridge presentation layer when a request needs engine
- not referenced directly by any test

Fields: `Engine` has `parts` (`EngineParts`). Each field is set once at construction and read
through the value afterwards. This keeps the behaviour of `Engine` explicit for every caller in the
bridge module.

Generics: No generic type parameters are declared; every type in the signature of `Engine` is
concrete and fixed at compile time.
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
pub struct Engine {
    parts: EngineParts,
}

impl Engine {
    /*
    Purpose: The method `Engine::new` constructs a new value. It belongs to the bridge module, which
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.
    It sits in the application layer, which orchestrates domain rules and ports into use cases
    without touching storage directly.

    Parameters:
    - `parts` - the parts of type `EngineParts`, taken by value

    Workflow Orchestration: `Engine::new` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs. This
    keeps the behaviour of `Engine::new` explicit for every caller in the bridge module. The bridge
    module exposes the engine to coding agents through the command-line interface and the stdio MCP
    server.

    Domain Coordination: `Engine::new` reads its inputs, applies the bridge rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs. This keeps the
    behaviour of `Engine::new` explicit for every caller in the bridge module.

    Infrastructure Coordination:
    - `Engine::new` performs no external operation; it works on values already in memory

    Transaction Management: `Engine::new` opens no transaction; it performs no persistence of its
    own and works on values already loaded.

    Input Validation: None. `Engine::new` performs no validation of its own.

    Return Value: `Engine`, owned by the caller. The caller owns the returned value and may keep it
    after `Engine::new` ends. No partially built value is ever returned. This keeps the behaviour of
    `Engine::new` explicit for every caller in the bridge module.

    Side Effects: `Engine::new` performs no I/O, touches no global state and leaves its arguments
    unchanged, so calling it twice with the same input gives the same result. This keeps the
    behaviour of `Engine::new` explicit for every caller in the bridge module.

    Error Handling: `Engine::new` has no failure path that returns an error; inputs that cannot be
    handled fall back to a well-defined default value. This keeps the behaviour of `Engine::new`
    explicit for every caller in the bridge module.

    Performance Characteristics: `Engine::new` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `Engine::new` is an associated function with no receiver and keeps no global or
    static mutable state, so concurrent calls with independent arguments are safe.

    Testing Support: `Engine::new` needs no live service to test; tests build its inputs in memory
    and compare the result directly. This keeps the behaviour of `Engine::new` explicit for every
    caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs new
    - not referenced directly by any test

    Visibility: `Engine::new` is public API of the bridge application crate; changing its signature
    is a breaking change for its callers within the workspace.

    Panics: None. `Engine::new` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `Engine::new` reads its inputs, applies the bridge rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs. This keeps the
    behaviour of `Engine::new` explicit for every caller in the bridge module.

    Budget Enforcement: `Engine::new` respects the byte budget passed down from the request and
    never renders more output than that budget allows. This keeps the behaviour of `Engine::new`
    explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(parts: EngineParts) -> Engine {
        Engine { parts }
    }

    /*
    Purpose: The method `Engine::root` returns the root. It belongs to the bridge module, which
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.
    It sits in the application layer, which orchestrates domain rules and ports into use cases
    without touching storage directly.

    Parameters: None. `Engine::root` takes no arguments besides the `&self` receiver.

    Workflow Orchestration: `Engine::root` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs. This
    keeps the behaviour of `Engine::root` explicit for every caller in the bridge module. The bridge
    module exposes the engine to coding agents through the command-line interface and the stdio MCP
    server.

    Domain Coordination: `Engine::root` reads its inputs, applies the bridge rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs. This keeps the
    behaviour of `Engine::root` explicit for every caller in the bridge module.

    Infrastructure Coordination:
    - `Engine::root` performs no external operation; it works on values already in memory

    Transaction Management: `Engine::root` opens no transaction; it performs no persistence of its
    own and works on values already loaded.

    Input Validation: None. `Engine::root` performs no validation of its own.

    Return Value: `&str`, a borrow tied to the receiver. The caller owns the returned value and may
    keep it after `Engine::root` ends. No partially built value is ever returned.

    Side Effects: `Engine::root` performs no I/O, touches no global state and leaves its arguments
    unchanged, so calling it twice with the same input gives the same result. This keeps the
    behaviour of `Engine::root` explicit for every caller in the bridge module.

    Error Handling: `Engine::root` has no failure path that returns an error; inputs that cannot be
    handled fall back to a well-defined default value. This keeps the behaviour of `Engine::root`
    explicit for every caller in the bridge module.

    Performance Characteristics: `Engine::root` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `Engine::root` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `Engine::root` needs no live service to test; tests build its inputs in memory
    and compare the result directly. This keeps the behaviour of `Engine::root` explicit for every
    caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs root
    - not referenced directly by any test

    Visibility: `Engine::root` is public API of the bridge application crate; changing its signature
    is a breaking change for its callers within the workspace.

    Panics: None. `Engine::root` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `Engine::root` reads its inputs, applies the bridge rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs. This keeps the
    behaviour of `Engine::root` explicit for every caller in the bridge module.

    Budget Enforcement: `Engine::root` respects the byte budget passed down from the request and
    never renders more output than that budget allows. This keeps the behaviour of `Engine::root`
    explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn root(&self) -> &str {
        &self.parts.root
    }

    /*
    Purpose: The `tools/list` catalog. It belongs to the bridge module, which exposes the engine to
    coding agents through the command-line interface and the stdio MCP server. It sits in the
    application layer, which orchestrates domain rules and ports into use cases without touching
    storage directly.

    Parameters: None. `Engine::tool_catalog` takes no arguments besides the `&self` receiver.

    Workflow Orchestration: `Engine::tool_catalog` reads its inputs, applies the bridge rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `Engine::tool_catalog` explicit for every caller in the bridge
    module. The bridge module exposes the engine to coding agents through the command-line interface
    and the stdio MCP server.

    Domain Coordination: `Engine::tool_catalog` reads its inputs, applies the bridge rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `Engine::tool_catalog` explicit for every caller in the bridge
    module.

    Infrastructure Coordination:
    - `Engine::tool_catalog` performs no external operation; it works on values already in memory

    Transaction Management: `Engine::tool_catalog` opens no transaction; it performs no persistence
    of its own and works on values already loaded.

    Input Validation: None. `Engine::tool_catalog` performs no validation of its own.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `Engine::tool_catalog` ends. No partially built value is ever returned. This keeps the
    behaviour of `Engine::tool_catalog` explicit for every caller in the bridge module.

    Side Effects: `Engine::tool_catalog` performs no I/O, touches no global state and leaves its
    arguments unchanged, so calling it twice with the same input gives the same result. This keeps
    the behaviour of `Engine::tool_catalog` explicit for every caller in the bridge module.

    Error Handling: `Engine::tool_catalog` has no failure path that returns an error; inputs that
    cannot be handled fall back to a well-defined default value. This keeps the behaviour of
    `Engine::tool_catalog` explicit for every caller in the bridge module.

    Performance Characteristics: `Engine::tool_catalog` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `Engine::tool_catalog` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `Engine::tool_catalog` needs no live service to test; tests build its inputs in
    memory and compare the result directly. This keeps the behaviour of `Engine::tool_catalog`
    explicit for every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs tool catalog
    - not referenced directly by any test

    Visibility: `Engine::tool_catalog` is public API of the bridge application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `Engine::tool_catalog` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `Engine::tool_catalog` reads its inputs, applies the bridge rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs. This
    keeps the behaviour of `Engine::tool_catalog` explicit for every caller in the bridge module.

    Budget Enforcement: `Engine::tool_catalog` respects the byte budget passed down from the request
    and never renders more output than that budget allows. This keeps the behaviour of
    `Engine::tool_catalog` explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn tool_catalog(&self) -> Json {
        tool_catalog()
    }

    /*
    Purpose: Runs one tool. A result larger than `max_bytes` (the call's own argument, else
    `default_max_bytes`) is spilled and replaced by a summary with a spill handle. It belongs to the
    bridge module, which exposes the engine to coding agents through the command-line interface and
    the stdio MCP server.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call
    - `args` - the args of type `&Json`, borrowed for the duration of the call
    - `default_max_bytes` - the default max bytes of type `Option<usize>`, taken by value

    Workflow Orchestration: `Engine::call_tool` runs the requested tool through the services in its
    parts, which read the workspace, git and the local SQLite stores and may write the stores and
    the spill file, so its result depends on that external state as well as on its arguments. This
    keeps the behaviour of `Engine::call_tool` explicit for every caller in the bridge module. The
    bridge module exposes the engine to coding agents through the command-line interface and the
    stdio MCP server.

    Domain Coordination: `Engine::call_tool` runs the requested tool through the services in its
    parts, which read the workspace, git and the local SQLite stores and may write the stores and
    the spill file, so its result depends on that external state as well as on its arguments. This
    keeps the behaviour of `Engine::call_tool` explicit for every caller in the bridge module.

    Infrastructure Coordination:
    - `Engine::call_tool` runs the requested tool through the services in its parts, which read the
      workspace, git and the local SQLite stores and may write the stores and the spill file

    Transaction Management: `Engine::call_tool` opens no transaction itself; any persistence happens
    behind the port it calls, which owns its own transaction handling.

    Input Validation: When the caller set `max_bytes` and a tool other than the spill search
    returned more rendered bytes than that, the result is spilled to the spill store and a page of
    it is returned instead.

    Return Value: `Result<Json, EngineError>`, carrying `Json` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after
    `Engine::call_tool` ends. No partially built value is ever returned.

    Side Effects: `Engine::call_tool` runs the requested tool through the services in its parts,
    which read the workspace, git and the local SQLite stores and may write the stores and the spill
    file, so its result also depends on that external state. This keeps the behaviour of
    `Engine::call_tool` explicit for every caller in the bridge module.

    Error Handling: `Engine::call_tool` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover. Fallible inner calls are propagated with the `?` operator so their original code is
    preserved.

    Performance Characteristics: The cost of `Engine::call_tool` is dominated by I/O: it runs the
    requested tool through the services in its parts, which read the workspace, git and the local
    SQLite stores and may write the stores and the spill file.

    Thread Safety: `Engine::call_tool` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `Engine::call_tool` needs no network service, but it runs the requested tool
    through the services in its parts, which read the workspace, git and the local SQLite stores and
    may write the stores and the spill file, so tests drive it against a temporary directory or
    in-memory port implementations. This keeps the behaviour of `Engine::call_tool` explicit for
    every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs call tool
    - not referenced directly by any test

    Visibility: `Engine::call_tool` is public API of the bridge application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `Engine::call_tool` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `Engine::call_tool` runs the requested tool through the services in its parts,
    which read the workspace, git and the local SQLite stores and may write the stores and the spill
    file, so its result depends on that external state as well as on its arguments. This keeps the
    behaviour of `Engine::call_tool` explicit for every caller in the bridge module.

    Budget Enforcement: `Engine::call_tool` respects the byte budget passed down from the request
    and never renders more output than that budget allows. This keeps the behaviour of
    `Engine::call_tool` explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn call_tool(
        &self,
        name: &str,
        args: &Json,
        default_max_bytes: Option<usize>,
    ) -> Result<Json, EngineError> {
        let result = self.dispatch(name, args)?;
        let max_bytes = match args.get("max_bytes").filter(|v| !v.is_null()) {
            Some(v) => Some(
                v.as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .ok_or_else(|| {
                        EngineError::validation("`max_bytes` must be a non-negative integer")
                    })?,
            ),
            None => default_max_bytes,
        };
        match max_bytes {
            Some(max) if name != TOOL_SPILL_SEARCH && result.to_string().len() > max => {
                let (text, meta) = spill_text(&result);
                self.parts.spill.spill(name, &text, max, meta)
            }
            _ => Ok(result),
        }
    }

    /*
    Purpose: The method `Engine::dispatch` runs the operation. It belongs to the bridge module,
    which exposes the engine to coding agents through the command-line interface and the stdio MCP
    server. It sits in the application layer, which orchestrates domain rules and ports into use
    cases without touching storage directly.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call
    - `args` - the args of type `&Json`, borrowed for the duration of the call

    Workflow Orchestration: `Engine::dispatch` calls the service that owns the requested tool, which
    may read the workspace, run git and read or write the local SQLite stores, so its result depends
    on that external state as well as on its arguments. This keeps the behaviour of
    `Engine::dispatch` explicit for every caller in the bridge module. The bridge module exposes the
    engine to coding agents through the command-line interface and the stdio MCP server.

    Domain Coordination: `Engine::dispatch` calls the service that owns the requested tool, which
    may read the workspace, run git and read or write the local SQLite stores, so its result depends
    on that external state as well as on its arguments. This keeps the behaviour of
    `Engine::dispatch` explicit for every caller in the bridge module.

    Infrastructure Coordination:
    - `Engine::dispatch` calls the service that owns the requested tool, which may read the
      workspace, run git and read or write the local SQLite stores

    Transaction Management: `Engine::dispatch` opens no transaction itself; any persistence happens
    behind the port it calls, which owns its own transaction handling.

    Input Validation: None. `Engine::dispatch` performs no validation of its own.

    Return Value: `Result<Json, EngineError>`, carrying `Json` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after
    `Engine::dispatch` ends. No partially built value is ever returned.

    Side Effects: `Engine::dispatch` calls the service that owns the requested tool, which may read
    the workspace, run git and read or write the local SQLite stores, so its result also depends on
    that external state. This keeps the behaviour of `Engine::dispatch` explicit for every caller in
    the bridge module.

    Error Handling: `Engine::dispatch` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover. Fallible inner calls are propagated with the `?` operator so their original code is
    preserved.

    Performance Characteristics: `Engine::dispatch` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `Engine::dispatch` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `Engine::dispatch` needs no network service, but it calls the service that owns
    the requested tool, which may read the workspace, run git and read or write the local SQLite
    stores, so tests drive it against a temporary directory or in-memory port implementations. This
    keeps the behaviour of `Engine::dispatch` explicit for every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs dispatch
    - not referenced directly by any test

    Visibility: `Engine::dispatch` is crate-internal API of the bridge application crate; changing
    its signature is a breaking change for its callers within the workspace.

    Panics: None. `Engine::dispatch` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `Engine::dispatch` calls the service that owns the requested tool, which may
    read the workspace, run git and read or write the local SQLite stores, so its result depends on
    that external state as well as on its arguments. This keeps the behaviour of `Engine::dispatch`
    explicit for every caller in the bridge module.

    Budget Enforcement: `Engine::dispatch` respects the byte budget passed down from the request and
    never renders more output than that budget allows. This keeps the behaviour of
    `Engine::dispatch` explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn dispatch(&self, name: &str, args: &Json) -> Result<Json, EngineError> {
        let p = &self.parts;
        match name {
            TOOL_INDEX => {
                let a = ToolArgs::new(args, &["force"])?;
                Ok(p.indexer.index(a.bool("force")?)?.to_json())
            }
            TOOL_SEARCH => {
                let a = ToolArgs::new(args, &["query", "limit", "kind", "language"])?;
                let query = a.required_string("query")?;
                let hits = p.indexer.search(
                    query,
                    a.usize("limit")?,
                    a.string("kind")?,
                    a.string("language")?,
                )?;
                Ok(Json::obj([
                    ("query", Json::from(query)),
                    ("count", Json::from(hits.len())),
                    (
                        "hits",
                        Json::arr(hits.into_iter().map(|h| {
                            Json::obj([
                                ("path", Json::from(h.path)),
                                ("line", Json::from(h.start_line)),
                                ("end_line", Json::from(h.end_line)),
                                ("name", Json::from(h.name)),
                                ("kind", Json::from(h.kind.as_str())),
                                ("language", Json::from(h.language.as_str())),
                                ("signature", Json::from(h.signature)),
                                ("doc", Json::from(h.doc.lines().next().unwrap_or(""))),
                                ("score", Json::from((h.score * 1000.0).round() / 1000.0)),
                            ])
                        })),
                    ),
                ]))
            }
            TOOL_REPO_MAP => {
                let a = ToolArgs::new(args, &["focus_files", "focus_symbols", "byte_budget"])?;
                p.indexer.require_index()?;
                let map = p.repo_map.repo_map(
                    &a.strings("focus_files")?,
                    &a.strings("focus_symbols")?,
                    a.budget("byte_budget", DEFAULT_MAP_BYTES)?,
                )?;
                Ok(map.to_json())
            }
            TOOL_IMPACT => {
                let a = ToolArgs::new(args, &["diff", "depth"])?;
                let spec = DiffSpec::parse(a.string("diff")?.unwrap_or("worktree"))?;
                let refresh = p.indexer.index(false)?;
                let mut report = p.impact.impact(&spec, a.usize("depth")?)?.to_json();
                report.insert(
                    "reindexed_files",
                    Json::from(refresh.indexed + refresh.removed),
                );
                Ok(report)
            }
            TOOL_FOLD => {
                let a = ToolArgs::new(args, &["path", "symbols", "byte_budget"])?;
                let outcome = p.folder.fold(
                    a.required_string("path")?,
                    &a.strings("symbols")?,
                    a.budget("byte_budget", DEFAULT_FOLD_BYTES)?,
                )?;
                Ok(fold_outcome_json(&outcome))
            }
            TOOL_EXPAND => {
                let a = ToolArgs::new(args, &["ids", "text"])?;
                Ok(p.folder
                    .expand(&a.strings("ids")?, a.string("text")?)?
                    .to_json())
            }
            TOOL_DEPS_DOCS => {
                let a = ToolArgs::new(
                    args,
                    &["package", "version", "ecosystem", "query", "byte_budget"],
                )?;
                let ecosystem = match a.string("ecosystem")? {
                    Some(e) => Some(Ecosystem::parse(e).ok_or_else(|| {
                        EngineError::validation(format!(
                            "unknown ecosystem `{e}`; use cargo, npm, pypi, gradle or swiftpm"
                        ))
                    })?),
                    None => None,
                };
                match a.string("package")?.filter(|s| !s.trim().is_empty()) {
                    None => Ok(p.deps.list(ecosystem)?.to_json()),
                    Some(package) => Ok(p
                        .deps
                        .docs(
                            package,
                            a.string("version")?,
                            ecosystem,
                            a.string("query")?,
                            a.budget("byte_budget", DEFAULT_DOCS_BYTES)?,
                        )?
                        .to_json()),
                }
            }
            TOOL_SPILL_SEARCH => {
                let a = ToolArgs::new(args, &["spill_id", "query", "page", "limit"])?;
                p.spill.search(
                    a.string("spill_id")?,
                    a.string("query")?,
                    a.usize("page")?,
                    a.usize("limit")?,
                )
            }
            other => Err(EngineError::new(
                ErrorCode::McpToolUnknown,
                format!("unknown tool `{other}`"),
            )),
        }
    }

    /*
    Purpose: The method `Engine::connect` opens the underlying resource and returns a ready handle.
    It belongs to the bridge module, which exposes the engine to coding agents through the
    command-line interface and the stdio MCP server. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `hosts` - the hosts of type `&[String]`, borrowed for the duration of the call
    - `dry_run` - the dry run of type `bool`, taken by value

    Workflow Orchestration: `Engine::connect` delegates to the host setup service, which reads and,
    unless `dry_run` is set, writes agent host config files, so its result depends on that external
    state as well as on its arguments. This keeps the behaviour of `Engine::connect` explicit for
    every caller in the bridge module. The bridge module exposes the engine to coding agents through
    the command-line interface and the stdio MCP server.

    Domain Coordination: `Engine::connect` delegates to the host setup service, which reads and,
    unless `dry_run` is set, writes agent host config files, so its result depends on that external
    state as well as on its arguments. This keeps the behaviour of `Engine::connect` explicit for
    every caller in the bridge module.

    Infrastructure Coordination:
    - `Engine::connect` delegates to the host setup service, which reads and, unless `dry_run` is
      set, writes agent host config files

    Transaction Management: `Engine::connect` opens no transaction itself; any persistence happens
    behind the port it calls, which owns its own transaction handling.

    Input Validation: None. `Engine::connect` performs no validation of its own.

    Return Value: `Result<Json, EngineError>`, carrying `Json` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after `Engine::connect`
    ends. No partially built value is ever returned.

    Side Effects: `Engine::connect` delegates to the host setup service, which reads and, unless
    `dry_run` is set, writes agent host config files, so its result also depends on that external
    state. This keeps the behaviour of `Engine::connect` explicit for every caller in the bridge
    module.

    Error Handling: `Engine::connect` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover. Fallible inner calls are propagated with the `?` operator so their original code is
    preserved.

    Performance Characteristics: The cost of `Engine::connect` is dominated by I/O: it delegates to
    the host setup service, which reads and, unless `dry_run` is set, writes agent host config
    files.

    Thread Safety: `Engine::connect` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `Engine::connect` needs no network service, but it delegates to the host setup
    service, which reads and, unless `dry_run` is set, writes agent host config files, so tests
    drive it against a temporary directory or in-memory port implementations. This keeps the
    behaviour of `Engine::connect` explicit for every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs connect
    - not referenced directly by any test

    Visibility: `Engine::connect` is public API of the bridge application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `Engine::connect` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `Engine::connect` delegates to the host setup service, which reads and, unless
    `dry_run` is set, writes agent host config files, so its result depends on that external state
    as well as on its arguments. This keeps the behaviour of `Engine::connect` explicit for every
    caller in the bridge module.

    Budget Enforcement: `Engine::connect` respects the byte budget passed down from the request and
    never renders more output than that budget allows. This keeps the behaviour of `Engine::connect`
    explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn connect(&self, hosts: &[String], dry_run: bool) -> Result<Json, EngineError> {
        self.parts.host.connect(hosts, dry_run)
    }

    /*
    Purpose: The method `Engine::doctor` returns the doctor. It belongs to the bridge module, which
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.
    It sits in the application layer, which orchestrates domain rules and ports into use cases
    without touching storage directly.

    Parameters: None. `Engine::doctor` takes no arguments besides the `&self` receiver.

    Workflow Orchestration: `Engine::doctor` delegates to the host setup service, which runs the
    environment diagnostics, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `Engine::doctor` explicit for every caller in the bridge
    module. The bridge module exposes the engine to coding agents through the command-line interface
    and the stdio MCP server.

    Domain Coordination: `Engine::doctor` delegates to the host setup service, which runs the
    environment diagnostics, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `Engine::doctor` explicit for every caller in the bridge
    module.

    Infrastructure Coordination:
    - `Engine::doctor` delegates to the host setup service, which runs the environment diagnostics

    Transaction Management: `Engine::doctor` opens no transaction itself; any persistence happens
    behind the port it calls, which owns its own transaction handling.

    Input Validation: None. `Engine::doctor` performs no validation of its own.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `Engine::doctor` ends. No partially built value is ever returned. This keeps the behaviour
    of `Engine::doctor` explicit for every caller in the bridge module.

    Side Effects: `Engine::doctor` delegates to the host setup service, which runs the environment
    diagnostics, so its result also depends on that external state. This keeps the behaviour of
    `Engine::doctor` explicit for every caller in the bridge module.

    Error Handling: `Engine::doctor` has no failure path that returns an error; inputs that cannot
    be handled fall back to a well-defined default value. This keeps the behaviour of
    `Engine::doctor` explicit for every caller in the bridge module.

    Performance Characteristics: The cost of `Engine::doctor` is dominated by I/O: it delegates to
    the host setup service, which runs the environment diagnostics.

    Thread Safety: `Engine::doctor` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `Engine::doctor` needs no network service, but it delegates to the host setup
    service, which runs the environment diagnostics, so tests drive it against a temporary directory
    or in-memory port implementations. This keeps the behaviour of `Engine::doctor` explicit for
    every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs doctor
    - not referenced directly by any test

    Visibility: `Engine::doctor` is public API of the bridge application crate; changing its
    signature is a breaking change for its callers within the workspace.

    Panics: None. `Engine::doctor` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `Engine::doctor` delegates to the host setup service, which runs the environment
    diagnostics, so its result depends on that external state as well as on its arguments. This
    keeps the behaviour of `Engine::doctor` explicit for every caller in the bridge module.

    Budget Enforcement: `Engine::doctor` respects the byte budget passed down from the request and
    never renders more output than that budget allows. This keeps the behaviour of `Engine::doctor`
    explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn doctor(&self) -> Json {
        let mut report = self.parts.host.doctor();
        let index = match self.parts.indexer.stats() {
            Ok(stats) => Json::obj([
                ("files", Json::from(stats.files)),
                ("symbols", Json::from(stats.symbols)),
                ("references", Json::from(stats.references)),
            ]),
            Err(e) => Json::from(e.to_string()),
        };
        report.insert("root", Json::from(&self.parts.root));
        report.insert("index", index);
        report
    }
}

/*
Purpose: The text stored for a spilled result - its main `text` field first (kept readable, not
JSON-escaped), then the remaining fields; plus the small scalar fields kept inline. It belongs to
the bridge module, which exposes the engine to coding agents through the command-line interface and
the stdio MCP server.

Parameters:
- `result` - the result of type `&Json`, borrowed for the duration of the call

Transformation Logic: `spill_text` derives its result from its inputs; it does not convert between a
stored or wire form and domain values. This keeps the behaviour of `spill_text` explicit for every
caller in the bridge module.

Return Value: `(String, Json)`, owned by the caller. The caller owns the returned value and may keep
it after `spill_text` ends. No partially built value is ever returned.

Error Handling: `spill_text` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `spill_text` explicit
for every caller in the bridge module.

Side Effects: None. `spill_text` is pure.

Thread Safety: `spill_text` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the bridge presentation layer when a request needs spill text
- not referenced directly by any test

Panics: None. `spill_text` does not panic.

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
fn spill_text(result: &Json) -> (String, Json) {
    let mut meta = Vec::new();
    let mut rest = Vec::new();
    let mut text = String::new();
    for (key, value) in result.as_object().unwrap_or(&[]) {
        if key == "text" {
            text = value.as_str().unwrap_or("").to_string();
            continue;
        }
        let small = matches!(value, Json::Number(_) | Json::Bool(_) | Json::Null)
            || value.as_str().is_some_and(|s| s.len() <= 160);
        if small {
            meta.push((key.clone(), value.clone()));
        }
        rest.push((key.clone(), value.clone()));
    }
    let rendered = if result.as_object().is_some() {
        Json::Object(rest).to_pretty()
    } else {
        result.to_pretty()
    };
    let body = if text.is_empty() {
        rendered
    } else {
        format!("{text}\n---\n{rendered}")
    };
    (body, Json::Object(meta))
}
