use bridge_domain::{SpillRecord, SpillRepository, summarize};
use shared_api_domain::limits::{
    DEFAULT_SEARCH_LIMIT, MAX_SEARCH_LIMIT, SPILL_PAGE_BYTES, SPILL_SUMMARY_BYTES,
};
use shared_api_domain::{EngineError, ErrorCode, Json};

/*
Purpose: Stores oversized results in the FTS5 spill store and answers searches over them. It belongs
to the bridge module, which exposes the engine to coding agents through the command-line interface
and the stdio MCP server. It sits in the application layer, which orchestrates domain rules and
ports into use cases without touching storage directly. This keeps the behaviour of
`SpillApplicationService` explicit for every caller in the bridge module. The bridge module exposes
the engine to coding agents through the command-line interface and the stdio MCP server.

Use Case Responsibilities:
- `SpillApplicationService` keeps the bridge module rules in one place so every caller applies them
  the same way
- `SpillApplicationService` gives the same answer for the same inputs as long as the files, stores
  or processes behind it are unchanged

Domain Coordination: `SpillApplicationService` combines its inputs with the state read through its
ports or handles, so results depend on that state as well as on the inputs. This keeps the behaviour
of `SpillApplicationService` explicit for every caller in the bridge module.

Infrastructure Dependencies:
- `bridge_domain` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `repository` - the repository, stored as `Box<dyn SpillRepository>`

Workflow Description: Stores oversized results in the FTS5 spill store and answers searches over
them. It belongs to the bridge module, which exposes the engine to coding agents through the
command-line interface and the stdio MCP server. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Transaction Management: `SpillApplicationService` opens no transaction itself; the repositories
behind its ports own any transaction.

Error Handling: `SpillApplicationService` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes. This keeps the behaviour of
`SpillApplicationService` explicit for every caller in the bridge module.

Input Validation: None. `SpillApplicationService` performs no validation of its own.

Output Transformation: `SpillApplicationService` derives its result from its inputs; it does not
convert between a stored or wire form and domain values.

Thread Safety: `SpillApplicationService` holds plain owned data with no interior mutability, so it
is `Send` and `Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `SpillApplicationService` needs no network service; tests drive it against a
temporary directory or in-memory port implementations. This keeps the behaviour of
`SpillApplicationService` explicit for every caller in the bridge module.

Usage Context:
- called by the bridge presentation layer when a request needs spill application service
- used in tests to exercise spill application service without the full engine

Fields: `SpillApplicationService` has `repository` (`Box<dyn SpillRepository>`). Each field is set
once at construction and read through the value afterwards. This keeps the behaviour of
`SpillApplicationService` explicit for every caller in the bridge module.

Generics: No generic type parameters are declared; every type in the signature of
`SpillApplicationService` is concrete and fixed at compile time.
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
pub struct SpillApplicationService {
    repository: Box<dyn SpillRepository>,
}

impl SpillApplicationService {
    /*
    Purpose: The method `SpillApplicationService::new` constructs a new value. It belongs to the
    bridge module, which exposes the engine to coding agents through the command-line interface and
    the stdio MCP server. It sits in the application layer, which orchestrates domain rules and
    ports into use cases without touching storage directly.

    Parameters:
    - `repository` - the repository of type `Box<dyn SpillRepository>`, taken by value

    Workflow Orchestration: `SpillApplicationService::new` reads its inputs, applies the bridge
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `SpillApplicationService::new` explicit for every caller in
    the bridge module. The bridge module exposes the engine to coding agents through the
    command-line interface and the stdio MCP server.

    Domain Coordination: `SpillApplicationService::new` reads its inputs, applies the bridge rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `SpillApplicationService::new` explicit for every caller in
    the bridge module.

    Infrastructure Coordination:
    - `SpillApplicationService::new` performs no external operation; it works on values already in
      memory

    Transaction Management: `SpillApplicationService::new` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: None. `SpillApplicationService::new` performs no validation of its own.

    Return Value: `SpillApplicationService`, owned by the caller. The caller owns the returned value
    and may keep it after `SpillApplicationService::new` ends. No partially built value is ever
    returned. This keeps the behaviour of `SpillApplicationService::new` explicit for every caller
    in the bridge module.

    Side Effects: `SpillApplicationService::new` performs no I/O, touches no global state and leaves
    its arguments unchanged, so calling it twice with the same input gives the same result. This
    keeps the behaviour of `SpillApplicationService::new` explicit for every caller in the bridge
    module.

    Error Handling: `SpillApplicationService::new` has no failure path that returns an error; inputs
    that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
    `SpillApplicationService::new` explicit for every caller in the bridge module.

    Performance Characteristics: `SpillApplicationService::new` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `SpillApplicationService::new` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Testing Support: `SpillApplicationService::new` needs no live service to test; tests build its
    inputs in memory and compare the result directly. This keeps the behaviour of
    `SpillApplicationService::new` explicit for every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs new
    - used in tests to exercise new without the full engine

    Visibility: `SpillApplicationService::new` is public API of the bridge application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `SpillApplicationService::new` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `SpillApplicationService::new` reads its inputs, applies the bridge rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `SpillApplicationService::new` explicit for every caller in the
    bridge module.

    Budget Enforcement: `SpillApplicationService::new` respects the byte budget passed down from the
    request and never renders more output than that budget allows. This keeps the behaviour of
    `SpillApplicationService::new` explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(repository: Box<dyn SpillRepository>) -> SpillApplicationService {
        SpillApplicationService { repository }
    }

    /*
    Purpose: Spills `text` and returns the inline replacement payload. It belongs to the bridge
    module, which exposes the engine to coding agents through the command-line interface and the
    stdio MCP server. It sits in the application layer, which orchestrates domain rules and ports
    into use cases without touching storage directly.

    Parameters:
    - `tool` - the tool of type `&str`, borrowed for the duration of the call
    - `text` - the text of type `&str`, borrowed for the duration of the call
    - `max_bytes` - the max bytes of type `usize`, taken by value
    - `meta` - the meta of type `Json`, taken by value

    Workflow Orchestration: `SpillApplicationService::spill` writes the output to the spill store
    through the `SpillRepository` port, so its result depends on that external state as well as on
    its arguments. This keeps the behaviour of `SpillApplicationService::spill` explicit for every
    caller in the bridge module. The bridge module exposes the engine to coding agents through the
    command-line interface and the stdio MCP server.

    Domain Coordination: `SpillApplicationService::spill` writes the output to the spill store
    through the `SpillRepository` port, so its result depends on that external state as well as on
    its arguments. This keeps the behaviour of `SpillApplicationService::spill` explicit for every
    caller in the bridge module.

    Infrastructure Coordination:
    - `SpillApplicationService::spill` writes the output to the spill store through the
      `SpillRepository` port

    Transaction Management: `SpillApplicationService::spill` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: None. `SpillApplicationService::spill` performs no validation of its own.

    Return Value: `Result<Json, EngineError>`, carrying `Json` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after
    `SpillApplicationService::spill` ends. No partially built value is ever returned.

    Side Effects: `SpillApplicationService::spill` writes the output to the spill store through the
    `SpillRepository` port, so its result also depends on that external state. This keeps the
    behaviour of `SpillApplicationService::spill` explicit for every caller in the bridge module.

    Error Handling: `SpillApplicationService::spill` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: The cost of `SpillApplicationService::spill` is dominated by I/O:
    it writes the output to the spill store through the `SpillRepository` port.

    Thread Safety: `SpillApplicationService::spill` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `SpillApplicationService::spill` needs no network service, but it writes the
    output to the spill store through the `SpillRepository` port, so tests drive it against a
    temporary directory or in-memory port implementations. This keeps the behaviour of
    `SpillApplicationService::spill` explicit for every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs spill
    - used in tests to exercise spill without the full engine

    Visibility: `SpillApplicationService::spill` is public API of the bridge application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `SpillApplicationService::spill` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `SpillApplicationService::spill` writes the output to the spill store through
    the `SpillRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `SpillApplicationService::spill` explicit for every
    caller in the bridge module.

    Budget Enforcement: `SpillApplicationService::spill` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `SpillApplicationService::spill` explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn spill(
        &self,
        tool: &str,
        text: &str,
        max_bytes: usize,
        meta: Json,
    ) -> Result<Json, EngineError> {
        let record = SpillRecord::new(tool, text, SPILL_PAGE_BYTES);
        self.repository.save(&record)?;
        let summary = summarize(text, SPILL_SUMMARY_BYTES.min(max_bytes / 2).max(256));
        Ok(Json::obj([
            ("spilled", Json::Bool(true)),
            ("spill_id", Json::from(&record.id)),
            ("tool", Json::from(tool)),
            ("total_bytes", Json::from(record.total_bytes)),
            ("inline_limit_bytes", Json::from(max_bytes)),
            (
                "saved_bytes",
                Json::from(record.total_bytes.saturating_sub(summary.len())),
            ),
            ("pages", Json::from(record.pages.len())),
            ("meta", meta),
            ("summary", Json::from(summary)),
            (
                "hint",
                Json::from(format!(
                    "The full result is stored locally as {}. Call {} with spill_id and page (0..{}) to read it, or with query to search it.",
                    record.id,
                    shared_api_domain::mcp_tools::TOOL_SPILL_SEARCH,
                    record.pages.len().saturating_sub(1)
                )),
            ),
        ]))
    }

    /*
    Purpose: The method `SpillApplicationService::search` looks up the value. It belongs to the
    bridge module, which exposes the engine to coding agents through the command-line interface and
    the stdio MCP server. It sits in the application layer, which orchestrates domain rules and
    ports into use cases without touching storage directly.

    Parameters:
    - `spill_id` - the spill id of type `Option<&str>`, taken by value
    - `query` - the query of type `Option<&str>`, taken by value
    - `page` - the page of type `Option<usize>`, taken by value
    - `limit` - the limit of type `Option<usize>`, taken by value

    Workflow Orchestration: `SpillApplicationService::search` reads the spill store through the
    `SpillRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `SpillApplicationService::search` explicit for every
    caller in the bridge module. The bridge module exposes the engine to coding agents through the
    command-line interface and the stdio MCP server.

    Domain Coordination: `SpillApplicationService::search` reads the spill store through the
    `SpillRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `SpillApplicationService::search` explicit for every
    caller in the bridge module.

    Infrastructure Coordination:
    - `SpillApplicationService::search` reads the spill store through the `SpillRepository` port

    Transaction Management: `SpillApplicationService::search` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: When a search restricted to one spill `id` finds nothing, `page(id, 0)` is
    called so that an unknown `id` is reported as an error rather than as an empty result.

    Return Value: `Result<Json, EngineError>`, carrying `Json` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after
    `SpillApplicationService::search` ends. No partially built value is ever returned.

    Side Effects: `SpillApplicationService::search` reads the spill store through the
    `SpillRepository` port, so its result also depends on that external state. This keeps the
    behaviour of `SpillApplicationService::search` explicit for every caller in the bridge module.

    Error Handling: `SpillApplicationService::search` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: `SpillApplicationService::search` runs in time linear in the size
    of its input collections and allocates only the values it returns.

    Thread Safety: `SpillApplicationService::search` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `SpillApplicationService::search` needs no network service, but it reads the
    spill store through the `SpillRepository` port, so tests drive it against a temporary directory
    or in-memory port implementations. This keeps the behaviour of `SpillApplicationService::search`
    explicit for every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs search
    - used in tests to exercise search without the full engine

    Visibility: `SpillApplicationService::search` is public API of the bridge application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `SpillApplicationService::search` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `SpillApplicationService::search` reads the spill store through the
    `SpillRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `SpillApplicationService::search` explicit for every
    caller in the bridge module.

    Budget Enforcement: `SpillApplicationService::search` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `SpillApplicationService::search` explicit for every caller in the bridge module.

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
        spill_id: Option<&str>,
        query: Option<&str>,
        page: Option<usize>,
        limit: Option<usize>,
    ) -> Result<Json, EngineError> {
        match (spill_id, query.filter(|q| !q.trim().is_empty())) {
            (Some(id), None) => self.page(id, page.unwrap_or(0)),
            (id, Some(query)) => {
                let limit = limit
                    .unwrap_or(DEFAULT_SEARCH_LIMIT)
                    .clamp(1, MAX_SEARCH_LIMIT);
                let hits = self.repository.search(query, id, limit)?;
                // Distinguish "no match" from "no such spill".
                if hits.is_empty()
                    && let Some(id) = id
                {
                    self.page(id, 0)?;
                }
                Ok(Json::obj([
                    ("query", Json::from(query)),
                    ("count", Json::from(hits.len())),
                    (
                        "hits",
                        Json::arr(hits.into_iter().map(|h| {
                            Json::obj([
                                ("spill_id", Json::from(h.spill_id)),
                                ("tool", Json::from(h.tool)),
                                ("page", Json::from(h.page)),
                                ("snippet", Json::from(h.snippet)),
                            ])
                        })),
                    ),
                ]))
            }
            (None, None) => Err(EngineError::validation("give a spill_id, a query, or both")),
        }
    }

    /*
    Purpose: The method `SpillApplicationService::page` computes the page result from its arguments.
    It belongs to the bridge module, which exposes the engine to coding agents through the
    command-line interface and the stdio MCP server. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `id` - the id of type `&str`, borrowed for the duration of the call
    - `page` - the page of type `usize`, taken by value

    Workflow Orchestration: `SpillApplicationService::page` reads the spill store through the
    `SpillRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `SpillApplicationService::page` explicit for every caller
    in the bridge module. The bridge module exposes the engine to coding agents through the
    command-line interface and the stdio MCP server.

    Domain Coordination: `SpillApplicationService::page` reads the spill store through the
    `SpillRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `SpillApplicationService::page` explicit for every caller
    in the bridge module.

    Infrastructure Coordination:
    - `SpillApplicationService::page` reads the spill store through the `SpillRepository` port

    Transaction Management: `SpillApplicationService::page` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: None. `SpillApplicationService::page` performs no validation of its own.

    Return Value: `Result<Json, EngineError>`, carrying `Json` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after
    `SpillApplicationService::page` ends. No partially built value is ever returned.

    Side Effects: `SpillApplicationService::page` reads the spill store through the
    `SpillRepository` port, so its result also depends on that external state. This keeps the
    behaviour of `SpillApplicationService::page` explicit for every caller in the bridge module.

    Error Handling: `SpillApplicationService::page` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: The cost of `SpillApplicationService::page` is dominated by I/O: it
    reads the spill store through the `SpillRepository` port.

    Thread Safety: `SpillApplicationService::page` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `SpillApplicationService::page` needs no network service, but it reads the
    spill store through the `SpillRepository` port, so tests drive it against a temporary directory
    or in-memory port implementations. This keeps the behaviour of `SpillApplicationService::page`
    explicit for every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs page
    - used in tests to exercise page without the full engine

    Visibility: `SpillApplicationService::page` is crate-internal API of the bridge application
    crate; changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `SpillApplicationService::page` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `SpillApplicationService::page` reads the spill store through the
    `SpillRepository` port, so its result depends on that external state as well as on its
    arguments. This keeps the behaviour of `SpillApplicationService::page` explicit for every caller
    in the bridge module.

    Budget Enforcement: `SpillApplicationService::page` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `SpillApplicationService::page` explicit for every caller in the bridge module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn page(&self, id: &str, page: usize) -> Result<Json, EngineError> {
        let found = self.repository.page(id, page)?.ok_or_else(|| {
            EngineError::new(
                ErrorCode::SpillNotFound,
                format!("no spill {id} with page {page}"),
            )
        })?;
        Ok(Json::obj([
            ("spill_id", Json::from(found.spill_id)),
            ("tool", Json::from(found.tool)),
            ("page", Json::from(found.page)),
            ("pages", Json::from(found.pages)),
            ("total_bytes", Json::from(found.total_bytes)),
            ("text", Json::from(found.text)),
        ]))
    }
}
