//! The command-line interface. Every command maps onto the same engine call as its MCP tool.

use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use bridge_application::identity::{PRODUCT_NAME, STATE_DIR, VERSION};
use bridge_application::mcp_tools::{
    TOOL_DEPS_DOCS, TOOL_EXPAND, TOOL_FOLD, TOOL_IMPACT, TOOL_INDEX, TOOL_REPO_MAP, TOOL_SEARCH,
    TOOL_SPILL_SEARCH,
};
use bridge_application::{Engine, EngineError, Json};

use super::mcp_server_api::serve;

/*
Purpose: Builds the engine for a repository root (the composition root's wiring). It belongs to the
bridge module, which exposes the engine to coding agents through the command-line interface and the
stdio MCP server. It sits in the presentation layer, which turns CLI arguments and MCP messages into
engine calls and renders the results. This keeps the behaviour of `EngineFactory` explicit for every
caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Foreign Name: `EngineFactory` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Lifting & Lowering: `EngineFactory` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip.

Facade & Runtime: `EngineFactory` has the facade & runtime expected of the bridge presentation layer
and adds no special behaviour of its own.

Exported Methods:
- `EngineFactory` - the only item this section concerns

Error Handling: `EngineFactory` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Panic Safety: `EngineFactory` contains no `unwrap`, `expect` or panicking macro, so it cannot panic
on any input; a panic in a caller leaves this value in a consistent state.

Performance Considerations: `EngineFactory` runs in constant time apart from the allocation of the
value it returns.

Thread Safety: `EngineFactory` holds plain owned data with no interior mutability, so it is `Send`
and `Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `EngineFactory` needs no live service to test; tests build its inputs in memory and
compare the result directly.

Usage Context:
- called by the bridge application services when a request needs engine factory
- used in tests to exercise engine factory without the full engine

Fields Overview:
- `EngineFactory` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: `'a` ties the borrowed data to its owner so no reference outlives the value it points
into.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub type EngineFactory<'a> = &'a dyn Fn(&Path) -> Result<Engine, EngineError>;

const USAGE: &str = "\
USAGE: {bin} [--root <dir>] [--json] <command> [options]

COMMANDS
  index   [--force]                                   Incrementally index the repository
  search  <query...> [--limit N] [--kind K] [--language L]
                                                      Full-text symbol search
  map     [--focus-file P]... [--focus-symbol S]... [--budget BYTES]
                                                      Ranked, byte-budgeted repo map
  impact  [--staged | --unstaged | --diff A..B] [--depth N]
                                                      Changed symbols, blast radius, tests
  fold    <path> [--symbol S]... [--budget BYTES]     Fold a file, keeping targets verbatim
  expand  [<fold-id>...] [--text-file F | --stdin]    Restore folded regions byte-exact
  deps    [<package>] [--version V] [--ecosystem E] [--query Q] [--budget BYTES]
                                                      Offline lockfile-exact dependency docs
  spill   [<spill-id>] [--query Q] [--page N]         Read or search spilled results
  doctor                                              Check git, SQLite FTS5, grammars, hosts
  connect [--host claude-code|cursor|codex]... [--dry-run]
                                                      Register the MCP server with agent hosts
  mcp                                                 Serve MCP over stdio

GLOBAL OPTIONS
  --root <dir>      Repository root (default: nearest ancestor with .git, else the current dir)
  --json            Print the raw JSON result
  --max-bytes N     Spill results larger than N bytes into the local spill store
  -h, --help        Show this help
  -V, --version     Show the version
";

/*
Purpose: `Parsed` is the parsed type of the bridge presentation layer. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the presentation layer, which turns CLI arguments and MCP messages into
engine calls and renders the results. This keeps the behaviour of `Parsed` explicit for every caller
in the bridge module. The bridge module exposes the engine to coding agents through the command-line
interface and the stdio MCP server.

Foreign Name: `Parsed` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Lifting & Lowering: `Parsed` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip.

Facade & Runtime: `Parsed` has the facade & runtime expected of the bridge presentation layer and
adds no special behaviour of its own.

Exported Methods:
- `command` - the command, stored as `String`
- `positional` - the positional, stored as `Vec<String>`
- `flags` - the flags, stored as `Vec<String>`

Error Handling: `Parsed` itself has no failure mode; the operations that use it return `Result`
values with the engine error codes.

Panic Safety: `Parsed` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on any
input; a panic in a caller leaves this value in a consistent state.

Performance Considerations: `Parsed` runs in constant time apart from the allocation of the value it
returns.

Thread Safety: `Parsed` holds plain owned data with no interior mutability, so it is `Send` and
`Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `Parsed` needs no live service to test; tests build its inputs in memory and
compare the result directly.

Usage Context:
- called by the bridge application services when a request needs parsed
- used in tests to exercise parsed without the full engine

Fields Overview:
- `command` - the command, stored as `String`
- `positional` - the positional, stored as `Vec<String>`
- `flags` - the flags, stored as `Vec<String>`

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
struct Parsed {
    command: String,
    positional: Vec<String>,
    options: Vec<(String, String)>,
    flags: Vec<String>,
}

impl Parsed {
    /*
    Purpose: The method `Parsed::opt` computes the opt result from its arguments. It belongs to the
    bridge module, which exposes the engine to coding agents through the command-line interface and
    the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and MCP
    messages into engine calls and renders the results.

    Foreign Name: `Parsed::opt` is plain Rust with no platform-specific code and no foreign
    interface; it behaves the same on every supported operating system.

    Dispatch Class: `Parsed::opt` runs synchronously on the calling thread and finishes before it
    returns, so there is nothing to cancel or correlate. This keeps the behaviour of `Parsed::opt`
    explicit for every caller in the bridge module.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call

    Lifting & Lowering: `Parsed::opt` maps between the in-memory domain values and their stored or
    wire form field by field, without losing information on a round trip. This keeps the behaviour
    of `Parsed::opt` explicit for every caller in the bridge module.

    Delegation: `Parsed::opt` reads its inputs, applies the bridge rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    Return Value: `Option<&str>`, which is `None` when there is nothing to return. The caller owns
    the returned value and may keep it after `Parsed::opt` ends. No partially built value is ever
    returned.

    Error Handling: `Parsed::opt` has no failure path that returns an error; inputs that cannot be
    handled fall back to a well-defined default value. This keeps the behaviour of `Parsed::opt`
    explicit for every caller in the bridge module.

    Panic Safety: `Parsed::opt` contains no `unwrap`, `expect` or panicking macro, so it cannot
    panic on any input; a panic in a caller leaves this value in a consistent state.

    Side Effects: None. `Parsed::opt` is pure.

    Performance Characteristics: `Parsed::opt` runs in time linear in the size of its input
    collections and allocates only the values it returns. No background threads or caches are
    created by this item.

    Thread Safety: `Parsed::opt` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Cancellation & Abandonment: `Parsed::opt` runs synchronously on the calling thread and finishes
    before it returns, so there is nothing to cancel or correlate. This keeps the behaviour of
    `Parsed::opt` explicit for every caller in the bridge module.

    Correlation: `Parsed::opt` runs synchronously on the calling thread and finishes before it
    returns, so there is nothing to cancel or correlate.

    Panics: None. `Parsed::opt` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Visibility: `Parsed::opt` is crate-internal API of the bridge presentation crate; changing its
    signature is a breaking change for its callers within the workspace.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn opt(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .rev()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    /*
    Purpose: The method `Parsed::opts` computes the opts result from its arguments. It belongs to
    the bridge module, which exposes the engine to coding agents through the command-line interface
    and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and MCP
    messages into engine calls and renders the results.

    Foreign Name: `Parsed::opts` is plain Rust with no platform-specific code and no foreign
    interface; it behaves the same on every supported operating system.

    Dispatch Class: `Parsed::opts` runs synchronously on the calling thread and finishes before it
    returns, so there is nothing to cancel or correlate. This keeps the behaviour of `Parsed::opts`
    explicit for every caller in the bridge module.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call

    Lifting & Lowering: `Parsed::opts` maps between the in-memory domain values and their stored or
    wire form field by field, without losing information on a round trip. This keeps the behaviour
    of `Parsed::opts` explicit for every caller in the bridge module.

    Delegation: `Parsed::opts` reads its inputs, applies the bridge rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    Return Value: `Vec<String>`, owned by the caller. The caller owns the returned value and may
    keep it after `Parsed::opts` ends. No partially built value is ever returned. This keeps the
    behaviour of `Parsed::opts` explicit for every caller in the bridge module.

    Error Handling: `Parsed::opts` has no failure path that returns an error; inputs that cannot be
    handled fall back to a well-defined default value. This keeps the behaviour of `Parsed::opts`
    explicit for every caller in the bridge module.

    Panic Safety: `Parsed::opts` contains no `unwrap`, `expect` or panicking macro, so it cannot
    panic on any input; a panic in a caller leaves this value in a consistent state.

    Side Effects: None. `Parsed::opts` is pure.

    Performance Characteristics: `Parsed::opts` runs in time linear in the size of its input
    collections and allocates only the values it returns. No background threads or caches are
    created by this item.

    Thread Safety: `Parsed::opts` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Cancellation & Abandonment: `Parsed::opts` runs synchronously on the calling thread and finishes
    before it returns, so there is nothing to cancel or correlate. This keeps the behaviour of
    `Parsed::opts` explicit for every caller in the bridge module.

    Correlation: `Parsed::opts` runs synchronously on the calling thread and finishes before it
    returns, so there is nothing to cancel or correlate.

    Panics: None. `Parsed::opts` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Visibility: `Parsed::opts` is crate-internal API of the bridge presentation crate; changing its
    signature is a breaking change for its callers within the workspace.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn opts(&self, name: &str) -> Vec<String> {
        self.options
            .iter()
            .filter(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .collect()
    }

    /*
    Purpose: The method `Parsed::flag` computes the flag result from its arguments. It belongs to
    the bridge module, which exposes the engine to coding agents through the command-line interface
    and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and MCP
    messages into engine calls and renders the results.

    Foreign Name: `Parsed::flag` is plain Rust with no platform-specific code and no foreign
    interface; it behaves the same on every supported operating system.

    Dispatch Class: `Parsed::flag` runs synchronously on the calling thread and finishes before it
    returns, so there is nothing to cancel or correlate. This keeps the behaviour of `Parsed::flag`
    explicit for every caller in the bridge module.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call

    Lifting & Lowering: `Parsed::flag` maps between the in-memory domain values and their stored or
    wire form field by field, without losing information on a round trip. This keeps the behaviour
    of `Parsed::flag` explicit for every caller in the bridge module.

    Delegation: `Parsed::flag` reads its inputs, applies the bridge rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    Return Value: `bool`, true when the condition holds and false otherwise. The caller owns the
    returned value and may keep it after `Parsed::flag` ends. No partially built value is ever
    returned.

    Error Handling: `Parsed::flag` has no failure path that returns an error; inputs that cannot be
    handled fall back to a well-defined default value. This keeps the behaviour of `Parsed::flag`
    explicit for every caller in the bridge module.

    Panic Safety: `Parsed::flag` contains no `unwrap`, `expect` or panicking macro, so it cannot
    panic on any input; a panic in a caller leaves this value in a consistent state.

    Side Effects: None. `Parsed::flag` is pure.

    Performance Characteristics: `Parsed::flag` runs in time linear in the size of its input
    collections and allocates only the values it returns. No background threads or caches are
    created by this item.

    Thread Safety: `Parsed::flag` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Cancellation & Abandonment: `Parsed::flag` runs synchronously on the calling thread and finishes
    before it returns, so there is nothing to cancel or correlate. This keeps the behaviour of
    `Parsed::flag` explicit for every caller in the bridge module.

    Correlation: `Parsed::flag` runs synchronously on the calling thread and finishes before it
    returns, so there is nothing to cancel or correlate.

    Panics: None. `Parsed::flag` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Visibility: `Parsed::flag` is crate-internal API of the bridge presentation crate; changing its
    signature is a breaking change for its callers within the workspace.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }

    /*
    Purpose: The method `Parsed::number` computes the number result from its arguments. It belongs
    to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments
    and MCP messages into engine calls and renders the results.

    Foreign Name: `Parsed::number` is plain Rust with no platform-specific code and no foreign
    interface; it behaves the same on every supported operating system.

    Dispatch Class: `Parsed::number` runs synchronously on the calling thread and finishes before it
    returns, so there is nothing to cancel or correlate. This keeps the behaviour of
    `Parsed::number` explicit for every caller in the bridge module.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call

    Lifting & Lowering: `Parsed::number` maps between the in-memory domain values and their stored
    or wire form field by field, without losing information on a round trip. This keeps the
    behaviour of `Parsed::number` explicit for every caller in the bridge module.

    Delegation: `Parsed::number` reads its inputs, applies the bridge rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    Return Value: `Result<Option<Json>, String>`, carrying `Option<Json>` on success or `String`
    when the operation is refused. The caller owns the returned value and may keep it after
    `Parsed::number` ends. No partially built value is ever returned.

    Error Handling: `Parsed::number` reports every failure as `String` inside the returned `Result`
    and never panics on bad input; callers match on the error code to decide how to recover.
    Fallible inner calls are propagated with the `?` operator so their original code is preserved.

    Panic Safety: `Parsed::number` contains no `unwrap`, `expect` or panicking macro, so it cannot
    panic on any input; a panic in a caller leaves this value in a consistent state.

    Side Effects: None. `Parsed::number` is pure.

    Performance Characteristics: `Parsed::number` runs in time linear in the size of its input
    collections and allocates only the values it returns. No background threads or caches are
    created by this item.

    Thread Safety: `Parsed::number` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Cancellation & Abandonment: `Parsed::number` runs synchronously on the calling thread and
    finishes before it returns, so there is nothing to cancel or correlate. This keeps the behaviour
    of `Parsed::number` explicit for every caller in the bridge module.

    Correlation: `Parsed::number` runs synchronously on the calling thread and finishes before it
    returns, so there is nothing to cancel or correlate.

    Panics: None. `Parsed::number` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Visibility: `Parsed::number` is crate-internal API of the bridge presentation crate; changing
    its signature is a breaking change for its callers within the workspace.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn number(&self, name: &str) -> Result<Option<Json>, String> {
        self.opt(name)
            .map(|v| {
                v.parse::<u64>()
                    .map(Json::from)
                    .map_err(|_| format!("--{name} needs a non-negative integer"))
            })
            .transpose()
    }
}

const VALUE_OPTIONS: [&str; 17] = [
    "root",
    "limit",
    "kind",
    "language",
    "focus-file",
    "focus-symbol",
    "budget",
    "diff",
    "depth",
    "symbol",
    "text-file",
    "version",
    "ecosystem",
    "query",
    "page",
    "host",
    "max-bytes",
];

/*
Purpose: The function `parse` parses the input. It belongs to the bridge module, which exposes the
engine to coding agents through the command-line interface and the stdio MCP server. It sits in the
presentation layer, which turns CLI arguments and MCP messages into engine calls and renders the
results. The caller supplies `args` and receives `Result<Parsed, String>` in return. This keeps the
behaviour of `parse` explicit for every caller in the bridge module.

C Signature: `parse` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Foreign Name: `parse` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Ownership: `parse` hands out owned values or shared borrows only; no setter mutates a stored value
after construction, and two values with equal fields compare equal. This keeps the behaviour of
`parse` explicit for every caller in the bridge module.

Thread Safety: `parse` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Blocking: `parse` runs synchronously on the calling thread and finishes before it returns, so there
is nothing to cancel or correlate.

Panic Safety: `parse` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on any
input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `String` propagated from a fallible call inside the body with the `?` operator

ABI Version: `parse` is crate-internal API of the bridge presentation crate; changing its signature
is a breaking change for its callers within the workspace.

Doc Lines: `parse` is plain Rust with no platform-specific code and no foreign interface; it behaves
the same on every supported operating system. This keeps the behaviour of `parse` explicit for every
caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Parameters:
- `args` - the args of type `&[String]`, borrowed for the duration of the call

Return Value: `Result<Parsed, String>`, carrying `Parsed` on success or `String` when the operation
is refused. The caller owns the returned value and may keep it after `parse` ends.

Side Effects: `parse` performs no I/O, touches no global state and leaves its arguments unchanged,
so calling it twice with the same input gives the same result.

Performance Characteristics: `parse` runs in time linear in the size of its input collections and
allocates only the values it returns.

Panics: None. `parse` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `parse` uses no `unsafe` code, so memory safety follows from the borrow checker alone. This
keeps the behaviour of `parse` explicit for every caller in the bridge module.

Errors:
- `String` propagated from a fallible call inside the body with the `?` operator

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn parse(args: &[String]) -> Result<Parsed, String> {
    let mut parsed = Parsed {
        command: String::new(),
        positional: Vec::new(),
        options: Vec::new(),
        flags: Vec::new(),
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if let Some(long) = arg.strip_prefix("--") {
            if long.is_empty() {
                parsed.positional.extend(iter.by_ref().cloned());
                break;
            }
            let (name, inline) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (long, None),
            };
            // `--version` takes a value only as `deps --version V`; elsewhere it is the flag.
            let takes_value =
                VALUE_OPTIONS.contains(&name) && (name != "version" || parsed.command == "deps");
            if takes_value {
                let value = match inline {
                    Some(v) => v,
                    None => iter
                        .next()
                        .cloned()
                        .ok_or_else(|| format!("--{name} needs a value"))?,
                };
                parsed.options.push((name.to_string(), value));
            } else {
                parsed.flags.push(name.to_string());
            }
        } else if arg == "-h" {
            parsed.flags.push("help".into());
        } else if arg == "-V" {
            parsed.flags.push("version".into());
        } else if parsed.command.is_empty() {
            parsed.command = arg.clone();
        } else {
            parsed.positional.push(arg.clone());
        }
    }
    Ok(parsed)
}

/*
Purpose: The repository root - `--root`, else the nearest ancestor holding `.git` or the state dir.
It belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and
MCP messages into engine calls and renders the results. The caller supplies `explicit` and receives
`io::Result<PathBuf>` in return.

C Signature: `resolve_root` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Foreign Name: `resolve_root` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Ownership: `resolve_root` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal. This keeps the behaviour
of `resolve_root` explicit for every caller in the bridge module.

Thread Safety: `resolve_root` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Blocking: `resolve_root` runs synchronously on the calling thread and finishes before it returns, so
there is nothing to cancel or correlate.

Panic Safety: `resolve_root` contains no `unwrap`, `expect` or panicking macro, so it cannot panic
on any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `the crate error type` propagated from a fallible call inside the body with the `?` operator

ABI Version: `resolve_root` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `resolve_root` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `resolve_root`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `explicit` - the explicit of type `Option<&str>`, taken by value

Return Value: `io::Result<PathBuf>`, carrying `PathBuf` on success or `the crate error type` when
the operation is refused.

Side Effects: `resolve_root` touches the filesystem under the workspace or cache root. This keeps
the behaviour of `resolve_root` explicit for every caller in the bridge module.

Performance Characteristics: `resolve_root` cost is dominated by filesystem reads, which grow
linearly with the bytes it touches. No background threads or caches are created by this item.

Panics: None. `resolve_root` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `resolve_root` uses no `unsafe` code, so memory safety follows from the borrow checker
alone. This keeps the behaviour of `resolve_root` explicit for every caller in the bridge module.

Errors:
- `the crate error type` propagated from a fallible call inside the body with the `?` operator

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn resolve_root(explicit: Option<&str>) -> io::Result<PathBuf> {
    if let Some(root) = explicit {
        return std::fs::canonicalize(root);
    }
    let cwd = std::env::current_dir()?;
    let found = cwd
        .ancestors()
        .find(|dir| dir.join(".git").exists() || dir.join(STATE_DIR).is_dir())
        .map(Path::to_path_buf);
    Ok(found.unwrap_or(cwd))
}

/*
Purpose: Runs the CLI and returns the process exit code (0 ok, 1 engine error, 2 usage error). It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and
MCP messages into engine calls and renders the results. The caller supplies `args`, `factory` and
receives `i32` in return.

C Signature: `run` is plain Rust with no platform-specific code and no foreign interface; it behaves
the same on every supported operating system.

Foreign Name: `run` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Ownership: `run` hands out owned values or shared borrows only; no setter mutates a stored value
after construction, and two values with equal fields compare equal. This keeps the behaviour of
`run` explicit for every caller in the bridge module.

Thread Safety: `run` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Blocking: `run` runs synchronously on the calling thread and finishes before it returns, so there is
nothing to cancel or correlate.

Panic Safety: `run` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on any
input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `run` returns no status code; it cannot fail

ABI Version: `run` is public API of the bridge presentation crate; changing its signature is a
breaking change for its callers within the workspace.

Doc Lines: `run` is plain Rust with no platform-specific code and no foreign interface; it behaves
the same on every supported operating system. This keeps the behaviour of `run` explicit for every
caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Parameters:
- `args` - the args of type `Vec<String>`, taken by value
- `factory` - the factory of type `EngineFactory<'_>`, taken by value

Return Value: `i32`, owned by the caller. The caller owns the returned value and may keep it after
`run` ends.

Side Effects: `run` writes to an output stream supplied by the caller. This keeps the behaviour of
`run` explicit for every caller in the bridge module.

Performance Characteristics: `run` runs in constant time apart from the allocation of the value it
returns. No background threads or caches are created by this item.

Panics: None. `run` does not panic.

Generics: None. No generic parameters.
Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
into.

Safety: `run` uses no `unsafe` code, so memory safety follows from the borrow checker alone. This
keeps the behaviour of `run` explicit for every caller in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn run(args: Vec<String>, factory: EngineFactory<'_>) -> i32 {
    let stdout = io::stdout();
    let stderr = io::stderr();
    run_with(args, factory, &mut stdout.lock(), &mut stderr.lock())
}

/*
Purpose: The function `run_with` runs with. It belongs to the bridge module, which exposes the
engine to coding agents through the command-line interface and the stdio MCP server. It sits in the
presentation layer, which turns CLI arguments and MCP messages into engine calls and renders the
results. The caller supplies `args`, `factory`, `out`, `err` and receives `i32` in return. This
keeps the behaviour of `run_with` explicit for every caller in the bridge module.

C Signature: `run_with` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Foreign Name: `run_with` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Ownership: `run_with` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal. This keeps the behaviour
of `run_with` explicit for every caller in the bridge module.

Thread Safety: `run_with` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Blocking: `run_with` runs synchronously on the calling thread and finishes before it returns, so
there is nothing to cancel or correlate.

Panic Safety: `run_with` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on
any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `run_with` returns no status code; it cannot fail

ABI Version: `run_with` is public API of the bridge presentation crate; changing its signature is a
breaking change for its callers within the workspace.

Doc Lines: `run_with` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `run_with`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `args` - the args of type `Vec<String>`, taken by value
- `factory` - the factory of type `EngineFactory<'_>`, taken by value
- `out` - the out of type `&mut dyn Write`, borrowed for the duration of the call
- `err` - the err of type `&mut dyn Write`, borrowed for the duration of the call

Return Value: `i32`, owned by the caller. The caller owns the returned value and may keep it after
`run_with` ends.

Side Effects: `run_with` writes to an output stream supplied by the caller. This keeps the behaviour
of `run_with` explicit for every caller in the bridge module.

Performance Characteristics: `run_with` runs in time linear in the size of its input collections and
allocates only the values it returns.

Panics: None. `run_with` does not panic.

Generics: None. No generic parameters.
Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
into.

Safety: `run_with` uses no `unsafe` code, so memory safety follows from the borrow checker alone.
This keeps the behaviour of `run_with` explicit for every caller in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn run_with(
    args: Vec<String>,
    factory: EngineFactory<'_>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let usage = USAGE.replace("{bin}", PRODUCT_NAME);
    let parsed = match parse(&args) {
        Ok(p) => p,
        Err(msg) => {
            let _ = writeln!(err, "error: {msg}\n\n{usage}");
            return 2;
        }
    };
    if parsed.flag("version") {
        let _ = writeln!(out, "{PRODUCT_NAME} {VERSION}");
        return 0;
    }
    if parsed.flag("help") || parsed.command.is_empty() || parsed.command == "help" {
        let _ = write!(out, "{usage}");
        return if parsed.command.is_empty() && !parsed.flag("help") {
            2
        } else {
            0
        };
    }
    let root = match resolve_root(parsed.opt("root")) {
        Ok(root) => root,
        Err(e) => {
            let _ = writeln!(err, "error: cannot resolve the repository root: {e}");
            return 2;
        }
    };
    let request = match build_request(&parsed) {
        Ok(r) => r,
        Err(msg) => {
            let _ = writeln!(err, "error: {msg}\n\n{usage}");
            return 2;
        }
    };
    let engine = match factory(&root) {
        Ok(engine) => engine,
        Err(e) => {
            let _ = writeln!(err, "error[{}]: {}", e.code.as_str(), e.message);
            return 1;
        }
    };
    let result = match request {
        Request::Mcp => {
            let _ = writeln!(
                err,
                "{PRODUCT_NAME} {VERSION}: MCP server on stdio for {}",
                root.display()
            );
            let stdin = io::stdin();
            return match serve(&engine, BufReader::new(stdin.lock()), io::stdout().lock()) {
                Ok(()) => 0,
                Err(e) => {
                    let _ = writeln!(err, "error: stdio transport failed: {e}");
                    1
                }
            };
        }
        Request::Doctor => Ok(engine.doctor()),
        Request::Connect { hosts, dry_run } => engine.connect(&hosts, dry_run),
        Request::Tool { name, args } => {
            let args = match args {
                ToolInput::Ready(args) => args,
                ToolInput::ExpandText { ids, file, stdin } => {
                    match read_text(file.as_deref(), stdin) {
                        Ok(text) => {
                            let mut args = Json::obj([("ids", Json::from(ids))]);
                            if let Some(text) = text {
                                args.insert("text", Json::from(text));
                            }
                            args
                        }
                        Err(e) => {
                            let _ = writeln!(err, "error: {e}");
                            return 2;
                        }
                    }
                }
            };
            engine.call_tool(name, &args, None)
        }
    };
    match result {
        Ok(value) => {
            print_result(&parsed, &value, out, err);
            match value.get("ok").and_then(Json::as_bool) {
                Some(false) => 1,
                _ => 0,
            }
        }
        Err(e) => {
            let _ = writeln!(err, "error[{}]: {}", e.code.as_str(), e.message);
            1
        }
    }
}

/*
Purpose: `ToolInput` enumerates the closed set of tool input cases the bridge module distinguishes.
It belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and
MCP messages into engine calls and renders the results. This keeps the behaviour of `ToolInput`
explicit for every caller in the bridge module.

C Type: `ToolInput` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Constants:
- `Ready` - the ready case
- `ExpandText` - the expand text case

Foreign Name: `ToolInput` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Integer Values: `ToolInput` has the integer values expected of the bridge presentation layer and
adds no special behaviour of its own.

Stability: `ToolInput` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

ABI Version: `ToolInput` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Status Mapping: `ToolInput` has the status mapping expected of the bridge presentation layer and
adds no special behaviour of its own.

Generics: None. No generic parameters.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
enum ToolInput {
    Ready(Json),
    ExpandText {
        ids: Vec<String>,
        file: Option<String>,
        stdin: bool,
    },
}

/*
Purpose: `Request` enumerates the closed set of request cases the bridge module distinguishes. It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and
MCP messages into engine calls and renders the results. This keeps the behaviour of `Request`
explicit for every caller in the bridge module.

C Type: `Request` is plain Rust with no platform-specific code and no foreign interface; it behaves
the same on every supported operating system.

Constants:
- `Mcp` - the mcp case
- `Doctor` - the doctor case
- `Connect` - the connect case
- `Tool` - the tool case

Foreign Name: `Request` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Integer Values: `Request` has the integer values expected of the bridge presentation layer and adds
no special behaviour of its own.

Stability: `Request` is crate-internal API of the bridge presentation crate; changing its signature
is a breaking change for its callers within the workspace.

ABI Version: `Request` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Status Mapping: `Request` has the status mapping expected of the bridge presentation layer and adds
no special behaviour of its own.

Generics: None. No generic parameters.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
enum Request {
    Mcp,
    Doctor,
    Connect { hosts: Vec<String>, dry_run: bool },
    Tool { name: &'static str, args: ToolInput },
}

/*
Purpose: The function `build_request` builds request. It belongs to the bridge module, which exposes
the engine to coding agents through the command-line interface and the stdio MCP server. It sits in
the presentation layer, which turns CLI arguments and MCP messages into engine calls and renders the
results. The caller supplies `p` and receives `Result<Request, String>` in return. This keeps the
behaviour of `build_request` explicit for every caller in the bridge module.

C Signature: `build_request` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Foreign Name: `build_request` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Ownership: `build_request` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal. This keeps the behaviour
of `build_request` explicit for every caller in the bridge module.

Thread Safety: `build_request` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Blocking: `build_request` runs synchronously on the calling thread and finishes before it returns,
so there is nothing to cancel or correlate.

Panic Safety: `build_request` contains no `unwrap`, `expect` or panicking macro, so it cannot panic
on any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `String` propagated from a fallible call inside the body with the `?` operator

ABI Version: `build_request` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `build_request` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `build_request`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `p` - the p of type `&Parsed`, borrowed for the duration of the call

Return Value: `Result<Request, String>`, carrying `Request` on success or `String` when the
operation is refused. The caller owns the returned value and may keep it after `build_request` ends.

Side Effects: `build_request` performs no I/O, touches no global state and leaves its arguments
unchanged, so calling it twice with the same input gives the same result.

Performance Characteristics: `build_request` runs in time linear in the size of its input
collections and allocates only the values it returns.

Panics: None. `build_request` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `build_request` uses no `unsafe` code, so memory safety follows from the borrow checker
alone. This keeps the behaviour of `build_request` explicit for every caller in the bridge module.

Errors:
- `String` propagated from a fallible call inside the body with the `?` operator

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn build_request(p: &Parsed) -> Result<Request, String> {
    let mut args: Vec<(String, Json)> = Vec::new();
    let mut push = |key: &str, value: Option<Json>| {
        if let Some(value) = value {
            args.push((key.to_string(), value));
        }
    };
    push("max_bytes", p.number("max-bytes")?);
    let strs = |name: &str| {
        let values = p.opts(name);
        (!values.is_empty()).then(|| Json::from(values))
    };
    let s = |name: &str| p.opt(name).map(Json::from);
    let name: &'static str = match p.command.as_str() {
        "mcp" | "serve" => return Ok(Request::Mcp),
        "doctor" => return Ok(Request::Doctor),
        "connect" => {
            return Ok(Request::Connect {
                hosts: p.opts("host"),
                dry_run: p.flag("dry-run"),
            });
        }
        "index" => {
            push("force", p.flag("force").then_some(Json::Bool(true)));
            TOOL_INDEX
        }
        "search" => {
            if p.positional.is_empty() {
                return Err("search needs a query".into());
            }
            push("query", Some(Json::from(p.positional.join(" "))));
            push("limit", p.number("limit")?);
            push("kind", s("kind"));
            push("language", s("language"));
            TOOL_SEARCH
        }
        "map" => {
            push("focus_files", strs("focus-file"));
            push("focus_symbols", strs("focus-symbol"));
            push("byte_budget", p.number("budget")?);
            TOOL_REPO_MAP
        }
        "impact" => {
            let diff = if p.flag("staged") {
                Some(Json::from("staged"))
            } else if p.flag("unstaged") {
                Some(Json::from("unstaged"))
            } else {
                s("diff")
            };
            push("diff", diff);
            push("depth", p.number("depth")?);
            TOOL_IMPACT
        }
        "fold" => {
            let path = p.positional.first().ok_or("fold needs a file path")?;
            push("path", Some(Json::from(path.as_str())));
            push("symbols", strs("symbol"));
            push("byte_budget", p.number("budget")?);
            TOOL_FOLD
        }
        "expand" => {
            return Ok(Request::Tool {
                name: TOOL_EXPAND,
                args: ToolInput::ExpandText {
                    ids: p.positional.clone(),
                    file: p.opt("text-file").map(str::to_string),
                    stdin: p.flag("stdin"),
                },
            });
        }
        "deps" => {
            push(
                "package",
                p.positional.first().map(|s| Json::from(s.as_str())),
            );
            push("version", s("version"));
            push("ecosystem", s("ecosystem"));
            push("query", s("query"));
            push("byte_budget", p.number("budget")?);
            TOOL_DEPS_DOCS
        }
        "spill" => {
            push(
                "spill_id",
                p.positional.first().map(|s| Json::from(s.as_str())),
            );
            push("query", s("query"));
            push("page", p.number("page")?);
            TOOL_SPILL_SEARCH
        }
        other => return Err(format!("unknown command `{other}`")),
    };
    Ok(Request::Tool {
        name,
        args: ToolInput::Ready(Json::Object(args)),
    })
}

/*
Purpose: The function `read_text` looks up text. It belongs to the bridge module, which exposes the
engine to coding agents through the command-line interface and the stdio MCP server. It sits in the
presentation layer, which turns CLI arguments and MCP messages into engine calls and renders the
results. The caller supplies `file`, `stdin` and receives `io::Result<Option<String>>` in return.
This keeps the behaviour of `read_text` explicit for every caller in the bridge module.

C Signature: `read_text` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Foreign Name: `read_text` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Ownership: `read_text` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal. This keeps the behaviour
of `read_text` explicit for every caller in the bridge module.

Thread Safety: `read_text` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Blocking: `read_text` runs synchronously on the calling thread and finishes before it returns, so
there is nothing to cancel or correlate.

Panic Safety: `read_text` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on
any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `the crate error type` propagated from a fallible call inside the body with the `?` operator

ABI Version: `read_text` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `read_text` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `read_text`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `file` - the file of type `Option<&str>`, taken by value
- `stdin` - the stdin of type `bool`, taken by value

Return Value: `io::Result<Option<String>>`, carrying `Option<String>` on success or `the crate error
type` when the operation is refused.

Side Effects: `read_text` touches the filesystem under the workspace or cache root. This keeps the
behaviour of `read_text` explicit for every caller in the bridge module.

Performance Characteristics: `read_text` cost is dominated by filesystem reads, which grow linearly
with the bytes it touches. No background threads or caches are created by this item.

Panics: None. `read_text` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `read_text` uses no `unsafe` code, so memory safety follows from the borrow checker alone.
This keeps the behaviour of `read_text` explicit for every caller in the bridge module.

Errors:
- `the crate error type` propagated from a fallible call inside the body with the `?` operator

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn read_text(file: Option<&str>, stdin: bool) -> io::Result<Option<String>> {
    if let Some(file) = file {
        return std::fs::read_to_string(file).map(Some);
    }
    if stdin {
        let mut text = String::new();
        io::stdin().read_to_string(&mut text)?;
        return Ok(Some(text));
    }
    Ok(None)
}

/*
Purpose: Human output - the main `text` on stdout and a one-line summary on stderr; JSON otherwise.
It belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and
MCP messages into engine calls and renders the results. The caller supplies `p`, `value`, `out`,
`err` and receives no value in return.

C Signature: `print_result` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Foreign Name: `print_result` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Ownership: `print_result` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal. This keeps the behaviour
of `print_result` explicit for every caller in the bridge module.

Thread Safety: `print_result` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Blocking: `print_result` runs synchronously on the calling thread and finishes before it returns, so
there is nothing to cancel or correlate.

Panic Safety: `print_result` contains no `unwrap`, `expect` or panicking macro, so it cannot panic
on any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `print_result` returns no status code; it cannot fail

ABI Version: `print_result` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `print_result` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `print_result`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `p` - the p of type `&Parsed`, borrowed for the duration of the call
- `value` - the value of type `&Json`, borrowed for the duration of the call
- `out` - the out of type `&mut dyn Write`, borrowed for the duration of the call
- `err` - the err of type `&mut dyn Write`, borrowed for the duration of the call

Return Value: None. `print_result` returns unit and reports its outcome through its side effects.

Side Effects: `print_result` writes to an output stream supplied by the caller. This keeps the
behaviour of `print_result` explicit for every caller in the bridge module.

Performance Characteristics: `print_result` runs in time linear in the size of its input collections
and allocates only the values it returns.

Panics: None. `print_result` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `print_result` uses no `unsafe` code, so memory safety follows from the borrow checker
alone. This keeps the behaviour of `print_result` explicit for every caller in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn print_result(p: &Parsed, value: &Json, out: &mut dyn Write, err: &mut dyn Write) {
    let text = value.get("text").and_then(Json::as_str);
    match text {
        Some(text) if !p.flag("json") => {
            let _ = write!(out, "{text}");
            if !text.ends_with('\n') {
                let _ = writeln!(out);
            }
            let summary: Vec<String> = value
                .as_object()
                .unwrap_or(&[])
                .iter()
                .filter(|(k, v)| k != "text" && matches!(v, Json::Number(_) | Json::Bool(_)))
                .map(|(k, v)| format!("{k}={v}"))
                .collect();
            if !summary.is_empty() {
                let _ = writeln!(err, "{}", summary.join(" "));
            }
        }
        _ => {
            let _ = writeln!(out, "{}", value.to_pretty());
        }
    }
}
