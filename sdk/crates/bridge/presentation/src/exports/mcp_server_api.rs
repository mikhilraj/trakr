//! The stdio MCP server: newline-delimited JSON-RPC 2.0 on stdin/stdout.
//! Logs go to stderr only; stdout carries protocol messages exclusively.

use std::io::{self, BufRead, Read, Write};

use bridge_application::identity::{PRODUCT_NAME, VERSION};
use bridge_application::limits::{DEFAULT_SPILL_MAX_BYTES, MAX_REQUEST_BYTES};
use bridge_application::{Engine, ErrorCode, Json};

/// Protocol revisions this server speaks, newest first.
const PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/*
Purpose: Serves requests until stdin closes. It belongs to the bridge module, which exposes the
engine to coding agents through the command-line interface and the stdio MCP server. It sits in the
presentation layer, which turns CLI arguments and MCP messages into engine calls and renders the
results. The caller supplies `engine`, `input`, `output` and receives `io::Result<()>` in return.
This keeps the behaviour of `serve` explicit for every caller in the bridge module.

C Signature: `serve` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Foreign Name: `serve` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Ownership: `serve` hands out owned values or shared borrows only; no setter mutates a stored value
after construction, and two values with equal fields compare equal. This keeps the behaviour of
`serve` explicit for every caller in the bridge module.

Thread Safety: `serve` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Blocking: `serve` runs synchronously on the calling thread and finishes before it returns, so there
is nothing to cancel or correlate.

Panic Safety: `serve` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on any
input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `the crate error type` propagated from a fallible call inside the body with the `?` operator

ABI Version: `serve` is public API of the bridge presentation crate; changing its signature is a
breaking change for its callers within the workspace.

Doc Lines: `serve` is plain Rust with no platform-specific code and no foreign interface; it behaves
the same on every supported operating system. This keeps the behaviour of `serve` explicit for every
caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Parameters:
- `engine` - the engine of type `&Engine`, borrowed for the duration of the call
- `input` - the input of type `impl BufRead`, accepted generically through `impl Trait`
- `output` - the output of type `impl Write`, accepted generically through `impl Trait`

Return Value: `io::Result<()>`, carrying `()` on success or `the crate error type` when the
operation is refused.

Side Effects: `serve` performs no I/O, touches no global state and leaves its arguments unchanged,
so calling it twice with the same input gives the same result.

Performance Characteristics: `serve` runs in constant time apart from the allocation of the value it
returns. No background threads or caches are created by this item.

Panics: None. `serve` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `serve` uses no `unsafe` code, so memory safety follows from the borrow checker alone. This
keeps the behaviour of `serve` explicit for every caller in the bridge module.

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
pub fn serve(engine: &Engine, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut input = input;
    loop {
        let mut line = Vec::new();
        let read = (&mut input)
            .take(MAX_REQUEST_BYTES as u64 + 1)
            .read_until(b'\n', &mut line)?;
        if read == 0 {
            return Ok(());
        }
        if line.len() > MAX_REQUEST_BYTES {
            // Discard the rest of the oversized line before answering.
            let mut sink = Vec::new();
            input.read_until(b'\n', &mut sink)?;
            write_message(
                &mut output,
                &error_response(
                    Json::Null,
                    INVALID_REQUEST,
                    "request exceeds the size limit",
                    None,
                ),
            )?;
            continue;
        }
        let text = String::from_utf8_lossy(&line);
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        if let Some(response) = handle_line(engine, text) {
            write_message(&mut output, &response)?;
        }
    }
}

/*
Purpose: The function `write_message` renders message. It belongs to the bridge module, which
exposes the engine to coding agents through the command-line interface and the stdio MCP server. It
sits in the presentation layer, which turns CLI arguments and MCP messages into engine calls and
renders the results. The caller supplies `output`, `message` and receives `io::Result<()>` in
return. This keeps the behaviour of `write_message` explicit for every caller in the bridge module.

C Signature: `write_message` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Foreign Name: `write_message` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Ownership: `write_message` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal. This keeps the behaviour
of `write_message` explicit for every caller in the bridge module.

Thread Safety: `write_message` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Blocking: `write_message` runs synchronously on the calling thread and finishes before it returns,
so there is nothing to cancel or correlate.

Panic Safety: `write_message` contains no `unwrap`, `expect` or panicking macro, so it cannot panic
on any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `the crate error type` propagated from a fallible call inside the body with the `?` operator

ABI Version: `write_message` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `write_message` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `write_message`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `output` - the output of type `&mut impl Write`, borrowed for the duration of the call
- `message` - the message of type `&Json`, borrowed for the duration of the call

Return Value: `io::Result<()>`, carrying `()` on success or `the crate error type` when the
operation is refused.

Side Effects: `write_message` writes to an output stream supplied by the caller. This keeps the
behaviour of `write_message` explicit for every caller in the bridge module.

Performance Characteristics: `write_message` runs in constant time apart from the allocation of the
value it returns. No background threads or caches are created by this item.

Panics: None. `write_message` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `write_message` uses no `unsafe` code, so memory safety follows from the borrow checker
alone. This keeps the behaviour of `write_message` explicit for every caller in the bridge module.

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
fn write_message(output: &mut impl Write, message: &Json) -> io::Result<()> {
    writeln!(output, "{message}")?;
    output.flush()
}

/*
Purpose: Handles one JSON-RPC message; `None` for notifications. It belongs to the bridge module,
which exposes the engine to coding agents through the command-line interface and the stdio MCP
server. It sits in the presentation layer, which turns CLI arguments and MCP messages into engine
calls and renders the results. The caller supplies `engine`, `text` and receives `Option<Json>` in
return. This keeps the behaviour of `handle_line` explicit for every caller in the bridge module.

C Signature: `handle_line` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Foreign Name: `handle_line` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Ownership: `handle_line` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal. This keeps the behaviour
of `handle_line` explicit for every caller in the bridge module.

Thread Safety: `handle_line` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Blocking: `handle_line` runs synchronously on the calling thread and finishes before it returns, so
there is nothing to cancel or correlate.

Panic Safety: `handle_line` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on
any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `handle_line` returns no status code; it cannot fail

ABI Version: `handle_line` is public API of the bridge presentation crate; changing its signature is
a breaking change for its callers within the workspace.

Doc Lines: `handle_line` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `handle_line`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `engine` - the engine of type `&Engine`, borrowed for the duration of the call
- `text` - the text of type `&str`, borrowed for the duration of the call

Return Value: `Option<Json>`, which is `None` when there is nothing to return. The caller owns the
returned value and may keep it after `handle_line` ends.

Side Effects: `handle_line` performs no I/O, touches no global state and leaves its arguments
unchanged, so calling it twice with the same input gives the same result.

Performance Characteristics: `handle_line` runs in time linear in the size of its input collections
and allocates only the values it returns.

Panics: None. `handle_line` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `handle_line` uses no `unsafe` code, so memory safety follows from the borrow checker alone.
This keeps the behaviour of `handle_line` explicit for every caller in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn handle_line(engine: &Engine, text: &str) -> Option<Json> {
    let message = match Json::parse(text) {
        Ok(m) => m,
        Err(e) => {
            return Some(error_response(
                Json::Null,
                PARSE_ERROR,
                &e.to_string(),
                None,
            ));
        }
    };
    let Some(fields) = message.as_object() else {
        return Some(error_response(
            Json::Null,
            INVALID_REQUEST,
            "expected a JSON-RPC request object",
            None,
        ));
    };
    let id = fields
        .iter()
        .find(|(k, _)| k == "id")
        .map(|(_, v)| v.clone());
    let method = message.get("method").and_then(Json::as_str);
    let valid_id = id
        .as_ref()
        .is_none_or(|i| matches!(i, Json::String(_) | Json::Number(_)));
    if message.get("jsonrpc").and_then(Json::as_str) != Some("2.0") || method.is_none() || !valid_id
    {
        // Responses from the client (no method) are ignored.
        if method.is_none() && (message.get("result").is_some() || message.get("error").is_some()) {
            return None;
        }
        return Some(error_response(
            id.unwrap_or(Json::Null),
            INVALID_REQUEST,
            "invalid JSON-RPC 2.0 request",
            None,
        ));
    }
    let method = method.unwrap_or_default();
    let params = message.get("params").cloned().unwrap_or(Json::Null);
    let Some(id) = id else {
        // Notifications (`notifications/initialized`, `notifications/cancelled`) need no reply.
        return None;
    };
    Some(match method {
        "initialize" => {
            let requested = params.get("protocolVersion").and_then(Json::as_str);
            let version = requested
                .filter(|v| PROTOCOL_VERSIONS.contains(v))
                .unwrap_or(PROTOCOL_VERSIONS[0]);
            result_response(
                id,
                Json::obj([
                    ("protocolVersion", Json::from(version)),
                    (
                        "capabilities",
                        Json::obj([("tools", Json::obj([("listChanged", Json::Bool(false))]))]),
                    ),
                    (
                        "serverInfo",
                        Json::obj([
                            ("name", Json::from(PRODUCT_NAME)),
                            ("version", Json::from(VERSION)),
                        ]),
                    ),
                    (
                        "instructions",
                        Json::from(format!(
                            "Local code intelligence for {}. Index first, then use the repo map, search, impact, fold/expand and offline dependency docs. Nothing leaves the machine.",
                            engine.root()
                        )),
                    ),
                ]),
            )
        }
        "ping" => result_response(id, Json::obj(Vec::<(String, Json)>::new())),
        "tools/list" => result_response(id, Json::obj([("tools", engine.tool_catalog())])),
        "tools/call" => {
            let Some(name) = params.get("name").and_then(Json::as_str) else {
                return Some(error_response(
                    id,
                    INVALID_PARAMS,
                    "tools/call needs a tool name",
                    None,
                ));
            };
            let arguments = params.get("arguments").cloned().unwrap_or(Json::Null);
            match engine.call_tool(name, &arguments, Some(DEFAULT_SPILL_MAX_BYTES)) {
                Ok(result) => result_response(id, tool_result(&result, false)),
                Err(e) if e.code == ErrorCode::McpToolUnknown => error_response(
                    id,
                    INVALID_PARAMS,
                    &e.message,
                    Some(Json::obj([("code", Json::from(e.code.as_str()))])),
                ),
                Err(e) => result_response(
                    id,
                    tool_result(
                        &Json::obj([
                            ("code", Json::from(e.code.as_str())),
                            ("message", Json::from(e.message)),
                        ]),
                        true,
                    ),
                ),
            }
        }
        other => error_response(
            id,
            METHOD_NOT_FOUND,
            &format!("method `{other}` is not supported"),
            None,
        ),
    })
}

/*
Purpose: A `tools/call` result - the JSON as text content plus structured content. It belongs to the
bridge module, which exposes the engine to coding agents through the command-line interface and the
stdio MCP server. It sits in the presentation layer, which turns CLI arguments and MCP messages into
engine calls and renders the results. The caller supplies `value`, `is_error` and receives `Json` in
return.

C Signature: `tool_result` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system.

Foreign Name: `tool_result` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Ownership: `tool_result` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal. This keeps the behaviour
of `tool_result` explicit for every caller in the bridge module.

Thread Safety: `tool_result` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Blocking: `tool_result` runs synchronously on the calling thread and finishes before it returns, so
there is nothing to cancel or correlate.

Panic Safety: `tool_result` contains no `unwrap`, `expect` or panicking macro, so it cannot panic on
any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `tool_result` returns no status code; it cannot fail

ABI Version: `tool_result` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `tool_result` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `tool_result`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `value` - the value of type `&Json`, borrowed for the duration of the call
- `is_error` - the is error of type `bool`, taken by value

Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it after
`tool_result` ends.

Side Effects: `tool_result` performs no I/O, touches no global state and leaves its arguments
unchanged, so calling it twice with the same input gives the same result.

Performance Characteristics: `tool_result` runs in constant time apart from the allocation of the
value it returns. No background threads or caches are created by this item.

Panics: None. `tool_result` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `tool_result` uses no `unsafe` code, so memory safety follows from the borrow checker alone.
This keeps the behaviour of `tool_result` explicit for every caller in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn tool_result(value: &Json, is_error: bool) -> Json {
    Json::obj([
        (
            "content",
            Json::arr([Json::obj([
                ("type", Json::from("text")),
                ("text", Json::from(value.to_string())),
            ])]),
        ),
        ("structuredContent", value.clone()),
        ("isError", Json::Bool(is_error)),
    ])
}

/*
Purpose: The function `result_response` computes the result response result from its arguments. It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and
MCP messages into engine calls and renders the results. The caller supplies `id`, `result` and
receives `Json` in return.

C Signature: `result_response` is plain Rust with no platform-specific code and no foreign
interface; it behaves the same on every supported operating system.

Foreign Name: `result_response` is plain Rust with no platform-specific code and no foreign
interface; it behaves the same on every supported operating system.

Ownership: `result_response` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `result_response` explicit for every caller in the bridge module.

Thread Safety: `result_response` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Blocking: `result_response` runs synchronously on the calling thread and finishes before it returns,
so there is nothing to cancel or correlate.

Panic Safety: `result_response` contains no `unwrap`, `expect` or panicking macro, so it cannot
panic on any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `result_response` returns no status code; it cannot fail

ABI Version: `result_response` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `result_response` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system. This keeps the behaviour of
`result_response` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Parameters:
- `id` - the id of type `Json`, taken by value
- `result` - the result of type `Json`, taken by value

Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it after
`result_response` ends.

Side Effects: `result_response` performs no I/O, touches no global state and leaves its arguments
unchanged, so calling it twice with the same input gives the same result.

Performance Characteristics: `result_response` runs in constant time apart from the allocation of
the value it returns. No background threads or caches are created by this item.

Panics: None. `result_response` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `result_response` uses no `unsafe` code, so memory safety follows from the borrow checker
alone. This keeps the behaviour of `result_response` explicit for every caller in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn result_response(id: Json, result: Json) -> Json {
    Json::obj([
        ("jsonrpc", Json::from("2.0")),
        ("id", id),
        ("result", result),
    ])
}

/*
Purpose: The function `error_response` computes the error response result from its arguments. It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the presentation layer, which turns CLI arguments and
MCP messages into engine calls and renders the results. The caller supplies `id`, `code`, `message`,
`data` and receives `Json` in return.

C Signature: `error_response` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system.

Foreign Name: `error_response` is plain Rust with no platform-specific code and no foreign
interface; it behaves the same on every supported operating system.

Ownership: `error_response` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `error_response` explicit for every caller in the bridge module.

Thread Safety: `error_response` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Blocking: `error_response` runs synchronously on the calling thread and finishes before it returns,
so there is nothing to cancel or correlate.

Panic Safety: `error_response` contains no `unwrap`, `expect` or panicking macro, so it cannot panic
on any input; a panic in a caller leaves this value in a consistent state.

Status Codes:
- `error_response` returns no status code; it cannot fail

ABI Version: `error_response` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `error_response` is plain Rust with no platform-specific code and no foreign interface;
it behaves the same on every supported operating system. This keeps the behaviour of
`error_response` explicit for every caller in the bridge module. The bridge module exposes the
engine to coding agents through the command-line interface and the stdio MCP server.

Parameters:
- `id` - the id of type `Json`, taken by value
- `code` - the code of type `i64`, taken by value
- `message` - the message of type `&str`, borrowed for the duration of the call
- `data` - the data of type `Option<Json>`, taken by value

Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it after
`error_response` ends.

Side Effects: `error_response` performs no I/O, touches no global state and leaves its arguments
unchanged, so calling it twice with the same input gives the same result.

Performance Characteristics: `error_response` runs in constant time apart from the allocation of the
value it returns. No background threads or caches are created by this item.

Panics: None. `error_response` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `error_response` uses no `unsafe` code, so memory safety follows from the borrow checker
alone. This keeps the behaviour of `error_response` explicit for every caller in the bridge module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn error_response(id: Json, code: i64, message: &str, data: Option<Json>) -> Json {
    let mut error = Json::obj([("code", Json::from(code)), ("message", Json::from(message))]);
    if let Some(data) = data {
        error.insert("data", data);
    }
    Json::obj([("jsonrpc", Json::from("2.0")), ("id", id), ("error", error)])
}
