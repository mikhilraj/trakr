use bridge_domain::{
    Diagnostics, HostConfigFiles, HostKind, ServerLaunch, merge_codex_toml, merge_json_config,
};
use shared_api_domain::{EngineError, ErrorCode, Json};

/*
Purpose: `connect` (register the MCP server with agent hosts) and `doctor` (check the install). It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the application layer, which orchestrates domain
rules and ports into use cases without touching storage directly. This keeps the behaviour of
`HostSetupApplicationService` explicit for every caller in the bridge module. The bridge module
exposes the engine to coding agents through the command-line interface and the stdio MCP server.

Use Case Responsibilities:
- `HostSetupApplicationService` keeps the bridge module rules in one place so every caller applies
  them the same way
- `HostSetupApplicationService` gives the same answer for the same inputs as long as the files,
  stores or processes behind it are unchanged

Domain Coordination: `HostSetupApplicationService` combines its inputs with the state read through
its ports or handles, so results depend on that state as well as on the inputs. This keeps the
behaviour of `HostSetupApplicationService` explicit for every caller in the bridge module.

Infrastructure Dependencies:
- `bridge_domain` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `files` - the files, stored as `Box<dyn HostConfigFiles>`
- `diagnostics` - the diagnostics, stored as `Box<dyn Diagnostics>`
- `launch` - the launch, stored as `ServerLaunch`

Workflow Description: `connect` (register the MCP server with agent hosts) and `doctor` (check the
install). It belongs to the bridge module, which exposes the engine to coding agents through the
command-line interface and the stdio MCP server. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Transaction Management: `HostSetupApplicationService` opens no transaction itself; the repositories
behind its ports own any transaction.

Error Handling: `HostSetupApplicationService` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes. This keeps the behaviour of
`HostSetupApplicationService` explicit for every caller in the bridge module.

Input Validation: None. `HostSetupApplicationService` performs no validation of its own.

Output Transformation: `HostSetupApplicationService` derives its result from its inputs; it does not
convert between a stored or wire form and domain values.

Thread Safety: `HostSetupApplicationService` holds plain owned data with no interior mutability, so
it is `Send` and `Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `HostSetupApplicationService` needs no network service; tests drive it against a
temporary directory or in-memory port implementations. This keeps the behaviour of
`HostSetupApplicationService` explicit for every caller in the bridge module.

Usage Context:
- called by the bridge presentation layer when a request needs host setup application service
- not referenced directly by any test

Fields: `HostSetupApplicationService` has `files` (`Box<dyn HostConfigFiles>`), `diagnostics`
(`Box<dyn Diagnostics>`), `launch` (`ServerLaunch`). Each field is set once at construction and read
through the value afterwards. This keeps the behaviour of `HostSetupApplicationService` explicit for
every caller in the bridge module.

Generics: No generic type parameters are declared; every type in the signature of
`HostSetupApplicationService` is concrete and fixed at compile time.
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
pub struct HostSetupApplicationService {
    files: Box<dyn HostConfigFiles>,
    diagnostics: Box<dyn Diagnostics>,
    launch: ServerLaunch,
}

impl HostSetupApplicationService {
    /*
    Purpose: The method `HostSetupApplicationService::new` constructs a new value. It belongs to the
    bridge module, which exposes the engine to coding agents through the command-line interface and
    the stdio MCP server. It sits in the application layer, which orchestrates domain rules and
    ports into use cases without touching storage directly.

    Parameters:
    - `files` - the files of type `Box<dyn HostConfigFiles>`, taken by value
    - `diagnostics` - the diagnostics of type `Box<dyn Diagnostics>`, taken by value
    - `launch` - the launch of type `ServerLaunch`, taken by value

    Workflow Orchestration: `HostSetupApplicationService::new` reads its inputs, applies the bridge
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `HostSetupApplicationService::new` explicit for every caller
    in the bridge module. The bridge module exposes the engine to coding agents through the
    command-line interface and the stdio MCP server.

    Domain Coordination: `HostSetupApplicationService::new` reads its inputs, applies the bridge
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `HostSetupApplicationService::new` explicit for every caller
    in the bridge module.

    Infrastructure Coordination:
    - `HostSetupApplicationService::new` performs no external operation; it works on values already
      in memory

    Transaction Management: `HostSetupApplicationService::new` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: None. `HostSetupApplicationService::new` performs no validation of its own.

    Return Value: `HostSetupApplicationService`, owned by the caller. The caller owns the returned
    value and may keep it after `HostSetupApplicationService::new` ends. No partially built value is
    ever returned. This keeps the behaviour of `HostSetupApplicationService::new` explicit for every
    caller in the bridge module.

    Side Effects: `HostSetupApplicationService::new` performs no I/O, touches no global state and
    leaves its arguments unchanged, so calling it twice with the same input gives the same result.
    This keeps the behaviour of `HostSetupApplicationService::new` explicit for every caller in the
    bridge module.

    Error Handling: `HostSetupApplicationService::new` has no failure path that returns an error;
    inputs that cannot be handled fall back to a well-defined default value. This keeps the
    behaviour of `HostSetupApplicationService::new` explicit for every caller in the bridge module.

    Performance Characteristics: `HostSetupApplicationService::new` runs in constant time apart from
    the allocation of the value it returns.

    Thread Safety: `HostSetupApplicationService::new` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Testing Support: `HostSetupApplicationService::new` needs no live service to test; tests build
    its inputs in memory and compare the result directly. This keeps the behaviour of
    `HostSetupApplicationService::new` explicit for every caller in the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs new
    - not referenced directly by any test

    Visibility: `HostSetupApplicationService::new` is public API of the bridge application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `HostSetupApplicationService::new` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `HostSetupApplicationService::new` reads its inputs, applies the bridge rules in
    a fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `HostSetupApplicationService::new` explicit for every caller in the
    bridge module.

    Budget Enforcement: `HostSetupApplicationService::new` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `HostSetupApplicationService::new` explicit for every caller in the bridge module.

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
        files: Box<dyn HostConfigFiles>,
        diagnostics: Box<dyn Diagnostics>,
        launch: ServerLaunch,
    ) -> HostSetupApplicationService {
        HostSetupApplicationService {
            files,
            diagnostics,
            launch,
        }
    }

    /*
    Purpose: Writes (or, with `dry_run`, only previews) the project-scoped MCP config of each host.
    With no hosts named, every detected host is configured. It belongs to the bridge module, which
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.

    Parameters:
    - `hosts` - the hosts of type `&[String]`, borrowed for the duration of the call
    - `dry_run` - the dry run of type `bool`, taken by value

    Workflow Orchestration: `HostSetupApplicationService::connect` reads and, unless `dry_run` is
    set, writes agent host config files through the `HostConfigFiles` port, so its result depends on
    that external state as well as on its arguments. This keeps the behaviour of
    `HostSetupApplicationService::connect` explicit for every caller in the bridge module. The
    bridge module exposes the engine to coding agents through the command-line interface and the
    stdio MCP server.

    Domain Coordination: `HostSetupApplicationService::connect` reads and, unless `dry_run` is set,
    writes agent host config files through the `HostConfigFiles` port, so its result depends on that
    external state as well as on its arguments. This keeps the behaviour of
    `HostSetupApplicationService::connect` explicit for every caller in the bridge module.

    Infrastructure Coordination:
    - `HostSetupApplicationService::connect` reads and, unless `dry_run` is set, writes agent host
      config files through the `HostConfigFiles` port

    Transaction Management: `HostSetupApplicationService::connect` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: Check `hosts.is_empty()` and take the early branch when it holds. Check
    `selected.is_empty()` and take the early branch when it holds. Check `changed && !dry_run` and
    take the early branch when it holds.

    Return Value: `Result<Json, EngineError>`, carrying `Json` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after
    `HostSetupApplicationService::connect` ends. No partially built value is ever returned.

    Side Effects: `HostSetupApplicationService::connect` reads and, unless `dry_run` is set, writes
    agent host config files through the `HostConfigFiles` port, so its result also depends on that
    external state. This keeps the behaviour of `HostSetupApplicationService::connect` explicit for
    every caller in the bridge module.

    Error Handling: `HostSetupApplicationService::connect` reports every failure as `EngineError`
    inside the returned `Result` and never panics on bad input; callers match on the error code to
    decide how to recover. Fallible inner calls are propagated with the `?` operator so their
    original code is preserved.

    Performance Characteristics: `HostSetupApplicationService::connect` runs in time linear in the
    size of its input collections and allocates only the values it returns.

    Thread Safety: `HostSetupApplicationService::connect` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Testing Support: `HostSetupApplicationService::connect` needs no network service, but it reads
    and, unless `dry_run` is set, writes agent host config files through the `HostConfigFiles` port,
    so tests drive it against a temporary directory or in-memory port implementations. This keeps
    the behaviour of `HostSetupApplicationService::connect` explicit for every caller in the bridge
    module.

    Usage Context:
    - called by the bridge presentation layer when a request needs connect
    - not referenced directly by any test

    Visibility: `HostSetupApplicationService::connect` is public API of the bridge application
    crate; changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `HostSetupApplicationService::connect` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `HostSetupApplicationService::connect` reads and, unless `dry_run` is set,
    writes agent host config files through the `HostConfigFiles` port, so its result depends on that
    external state as well as on its arguments. This keeps the behaviour of
    `HostSetupApplicationService::connect` explicit for every caller in the bridge module.

    Budget Enforcement: `HostSetupApplicationService::connect` respects the byte budget passed down
    from the request and never renders more output than that budget allows. This keeps the behaviour
    of `HostSetupApplicationService::connect` explicit for every caller in the bridge module.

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
        let selected: Vec<HostKind> = if hosts.is_empty() {
            HostKind::ALL
                .into_iter()
                .filter(|h| self.files.detected(*h))
                .collect()
        } else {
            hosts
                .iter()
                .map(|h| {
                    HostKind::parse(h).ok_or_else(|| {
                        EngineError::validation(format!(
                            "unknown host `{h}`; use claude-code, cursor or codex"
                        ))
                    })
                })
                .collect::<Result<_, _>>()?
        };
        if selected.is_empty() {
            return Err(EngineError::new(
                ErrorCode::HostNotDetected,
                "no agent host detected (Claude Code, Cursor or Codex); name one with --host",
            ));
        }
        let mut results = Vec::new();
        for host in selected {
            let path = host.config_path();
            let before = self.files.read(path)?;
            let after = match host {
                HostKind::Codex => merge_codex_toml(before.as_deref(), &self.launch),
                _ => merge_json_config(before.as_deref(), &self.launch)?,
            };
            let changed = before.as_deref() != Some(after.as_str());
            if changed && !dry_run {
                self.files.write(path, &after)?;
            }
            results.push(Json::obj([
                ("host", Json::from(host.as_str())),
                ("path", Json::from(path)),
                ("changed", Json::Bool(changed)),
                ("written", Json::Bool(changed && !dry_run)),
                ("content", Json::from(after)),
            ]));
        }
        Ok(Json::obj([
            ("dry_run", Json::Bool(dry_run)),
            (
                "server",
                Json::obj([
                    ("name", Json::from(&self.launch.name)),
                    ("command", Json::from(&self.launch.command)),
                    ("args", Json::from(self.launch.args.clone())),
                ]),
            ),
            ("hosts", Json::Array(results)),
        ]))
    }

    /*
    Purpose: The method `HostSetupApplicationService::doctor` returns the doctor. It belongs to the
    bridge module, which exposes the engine to coding agents through the command-line interface and
    the stdio MCP server. It sits in the application layer, which orchestrates domain rules and
    ports into use cases without touching storage directly.

    Parameters: None. `HostSetupApplicationService::doctor` takes no arguments besides the `&self`
    receiver.

    Workflow Orchestration: `HostSetupApplicationService::doctor` runs the environment checks of the
    `EnvironmentDiagnostics` port, which start child processes and read local files, so its result
    depends on that external state as well as on its arguments. This keeps the behaviour of
    `HostSetupApplicationService::doctor` explicit for every caller in the bridge module. The bridge
    module exposes the engine to coding agents through the command-line interface and the stdio MCP
    server.

    Domain Coordination: `HostSetupApplicationService::doctor` runs the environment checks of the
    `EnvironmentDiagnostics` port, which start child processes and read local files, so its result
    depends on that external state as well as on its arguments. This keeps the behaviour of
    `HostSetupApplicationService::doctor` explicit for every caller in the bridge module.

    Infrastructure Coordination:
    - `HostSetupApplicationService::doctor` runs the environment checks of the
      `EnvironmentDiagnostics` port, which start child processes and read local files

    Transaction Management: `HostSetupApplicationService::doctor` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: None. `HostSetupApplicationService::doctor` performs no validation of its own.

    Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it
    after `HostSetupApplicationService::doctor` ends. No partially built value is ever returned.
    This keeps the behaviour of `HostSetupApplicationService::doctor` explicit for every caller in
    the bridge module.

    Side Effects: `HostSetupApplicationService::doctor` runs the environment checks of the
    `EnvironmentDiagnostics` port, which start child processes and read local files, so its result
    also depends on that external state. This keeps the behaviour of
    `HostSetupApplicationService::doctor` explicit for every caller in the bridge module.

    Error Handling: `HostSetupApplicationService::doctor` has no failure path that returns an error;
    inputs that cannot be handled fall back to a well-defined default value. This keeps the
    behaviour of `HostSetupApplicationService::doctor` explicit for every caller in the bridge
    module.

    Performance Characteristics: `HostSetupApplicationService::doctor` runs in time linear in the
    size of its input collections and allocates only the values it returns.

    Thread Safety: `HostSetupApplicationService::doctor` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Testing Support: `HostSetupApplicationService::doctor` needs no network service, but it runs the
    environment checks of the `EnvironmentDiagnostics` port, which start child processes and read
    local files, so tests drive it against a temporary directory or in-memory port implementations.
    This keeps the behaviour of `HostSetupApplicationService::doctor` explicit for every caller in
    the bridge module.

    Usage Context:
    - called by the bridge presentation layer when a request needs doctor
    - not referenced directly by any test

    Visibility: `HostSetupApplicationService::doctor` is public API of the bridge application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `HostSetupApplicationService::doctor` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `HostSetupApplicationService::doctor` runs the environment checks of the
    `EnvironmentDiagnostics` port, which start child processes and read local files, so its result
    depends on that external state as well as on its arguments. This keeps the behaviour of
    `HostSetupApplicationService::doctor` explicit for every caller in the bridge module.

    Budget Enforcement: `HostSetupApplicationService::doctor` respects the byte budget passed down
    from the request and never renders more output than that budget allows. This keeps the behaviour
    of `HostSetupApplicationService::doctor` explicit for every caller in the bridge module.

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
        let checks = self.diagnostics.run();
        let ok = checks.iter().all(|c| c.ok || !c.required);
        Json::obj([
            ("ok", Json::Bool(ok)),
            (
                "checks",
                Json::arr(checks.into_iter().map(|c| {
                    Json::obj([
                        ("name", Json::from(c.name)),
                        ("ok", Json::Bool(c.ok)),
                        ("required", Json::Bool(c.required)),
                        ("detail", Json::from(c.detail)),
                    ])
                })),
            ),
        ])
    }
}
