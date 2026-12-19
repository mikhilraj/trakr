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
Purpose: Runs the stdio MCP server loop for one client session. It reads newline-delimited JSON-RPC
messages from `input` until the client closes it, answers each message through `handle_line`, and
writes every response as one JSON line to `output`. A request line longer than `MAX_REQUEST_BYTES`
is answered with an invalid-request error instead of being parsed. It sits in the presentation
layer, which turns CLI arguments and MCP messages into engine calls.

C Signature: `serve` is plain Rust with no foreign interface; it behaves the same on every supported
operating system.

Foreign Name: `serve` is not exported under any foreign name; the `mcp` command of the command-line
interface calls it from Rust.

Ownership: `serve` borrows `engine` for the whole session and takes ownership of `input` and
`output`, which it drops when the loop ends. Requests and responses are owned values that live only
for the iteration that handles them.

Thread Safety: `serve` keeps no global or static mutable state and handles one message at a time on
the calling thread; running several sessions at once is as safe as sharing the borrowed `Engine`.

Blocking: `serve` blocks the calling thread until `input` reaches end of file or a read or write
fails, so it runs for as long as the client keeps the stream open.

Panic Safety: `serve` contains no `unwrap`, `expect` or panicking macro of its own; a panic could
only come from the engine code a tool call runs.

Status Codes:
- `std::io::Error` from reading `input` or writing `output`, propagated with the `?` operator

ABI Version: `serve` is public API of the bridge presentation crate; changing its signature is a
breaking change for its callers within the workspace.

Doc Lines: Requests are read through `read_request`, which holds at most `MAX_REQUEST_BYTES + 1`
bytes of a line and drains the rest of an oversized line through the reader's own fixed buffer, so a
client cannot exhaust memory by sending a huge line without a newline. Blank lines are skipped and
notifications get no reply.

Parameters:
- `engine` - the engine that runs every tool call
- `input` - the client's request stream, read line by line
- `output` - the client's response stream, one JSON message per line

Return Value: `io::Result<()>`: `Ok(())` when `input` reaches end of file, or the first
`std::io::Error` from reading `input` or writing `output`.

Side Effects: `serve` reads `input`, writes and flushes `output`, and runs each request on the
engine, whose tools read the workspace, run git and read or write the local stores.

Performance Characteristics: `serve` is an unbounded loop whose cost grows with the number and size
of the requests and with the work each tool call does; it holds at most one request line of
`MAX_REQUEST_BYTES + 1` bytes in memory.

Panics: None. `serve` does not call a panicking function itself.

Generics: `input` is `impl BufRead` and `output` is `impl Write`, monomorphised per stream type.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `serve` uses no `unsafe` code, so memory safety follows from the borrow checker alone,
whatever the client sends.

Errors:
- `std::io::Error` from reading `input` or writing `output`, propagated with the `?` operator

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
        let line = match read_request(&mut input)? {
            Incoming::Eof => return Ok(()),
            Incoming::Line(line) => line,
            Incoming::Oversized => {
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
        };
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
Purpose: `Incoming` is what `read_request` found on the client's request stream: the end of input,
one request line that fits the size limit, or a line longer than `MAX_REQUEST_BYTES` whose bytes
have already been thrown away. It lets `serve` answer an oversized request with an error without
ever holding the whole line in memory. Each variant carries only what `serve` needs to act on it.

C Type: `Incoming` is a private Rust enum of the presentation crate and never crosses a foreign
interface.

Foreign Name: `Incoming` is not exported under any foreign name; only `serve` and `read_request` use
it.

Integer Values: `Incoming` has no explicit discriminants, and no caller casts it to an integer or
depends on its integer representation in any way.

Stability: `Incoming` is private to `mcp_server_api.rs`, so its variants may change with the server
loop without affecting any other crate.

ABI Version: `Incoming` is private Rust code and is not part of any binary interface.

Status Mapping: `serve` returns on `Eof`, handles a `Line` through `handle_line`, and answers
`Oversized` with a JSON-RPC invalid-request error.

Constants:
- `Eof` - the client closed its request stream
- `Line` - one request line of at most `MAX_REQUEST_BYTES` bytes, its newline included when present
- `Oversized` - a line longer than `MAX_REQUEST_BYTES`, already discarded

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
enum Incoming {
    /// The input is closed.
    Eof,
    /// A line of at most `MAX_REQUEST_BYTES` bytes, its newline included when present.
    Line(Vec<u8>),
    /// A line longer than `MAX_REQUEST_BYTES`; its bytes have already been discarded.
    Oversized,
}

/*
Purpose: Reads the next request line from `input` while holding at most `MAX_REQUEST_BYTES + 1`
bytes of it in memory. A line that fits, its newline included, comes back as `Incoming::Line`; a
longer line is discarded up to its newline through `discard_line` and reported as
`Incoming::Oversized`; a closed input is `Incoming::Eof`. A line of exactly the limit plus its
newline is accepted, so the line after it is never swallowed.

C Signature: `read_request` is private Rust code with no foreign interface or platform-specific
behaviour.

Foreign Name: `read_request` is not exported under any foreign name; only `serve` and the unit tests
call it.

Ownership: `read_request` borrows `input` mutably for the call and returns the request bytes as an
owned vector, so the caller keeps the line after the next read without copying it again.

Thread Safety: `read_request` keeps no global or static mutable state; it reads only through the
mutable borrow of `input`, so it is as thread-safe as the reader the caller passes in.

Blocking: `read_request` blocks until `input` yields a newline, reaches end of file, or fails.

Panic Safety: `read_request` contains no `unwrap`, `expect`, indexing or panicking macro, so it does
not panic on any input.

Status Codes:
- `std::io::Error` from reading `input`, propagated with the `?` operator

ABI Version: `read_request` is private to the presentation crate and is not part of any public or
binary interface.

Doc Lines: The size check counts the line without its trailing newline. When the limit is exceeded
and no newline has been read yet, the rest of the line is drained through the reader's own fixed
buffer, so memory stays bounded even if the client never sends a newline.

Parameters:
- `input` - the client's request stream, advanced past the line that was read or discarded

Return Value: `io::Result<Incoming>`: the line that was read, the fact that an oversized line was
discarded, or end of input; an I/O error otherwise.

Side Effects: `read_request` consumes bytes from `input`; it writes nothing and touches no other
state.

Performance Characteristics: `read_request` is linear in the number of bytes it consumes and
allocates at most `MAX_REQUEST_BYTES + 1` bytes for one line.

Panics: None. `read_request` does not panic.

Generics: `input` is `impl BufRead`, so each call is monomorphised for the concrete reader.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `read_request` uses no `unsafe` code, so memory safety follows from the borrow checker
alone, whatever bytes the client sends.

Errors:
- `std::io::Error` from reading `input`, propagated with the `?` operator

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn read_request(input: &mut impl BufRead) -> io::Result<Incoming> {
    let mut line = Vec::new();
    let read = (&mut *input)
        .take(MAX_REQUEST_BYTES as u64 + 1)
        .read_until(b'\n', &mut line)?;
    if read == 0 {
        return Ok(Incoming::Eof);
    }
    let complete = line.last() == Some(&b'\n');
    if line.len() - usize::from(complete) <= MAX_REQUEST_BYTES {
        return Ok(Incoming::Line(line));
    }
    if !complete {
        discard_line(input)?;
    }
    Ok(Incoming::Oversized)
}

/*
Purpose: Discards the rest of an oversized request line from `input`, up to and including the next
newline or the end of input. It works only through the reader's own fixed buffer with `fill_buf` and
`consume`, so a line of any length without a newline never grows memory; the unbounded `read_until`
into a vector that it replaces could exhaust memory on such a line.

C Signature: `discard_line` is private Rust code with no foreign interface or platform-specific
behaviour.

Foreign Name: `discard_line` is not exported under any foreign name; only `read_request` calls it.

Ownership: `discard_line` borrows `input` mutably for the call and keeps no copy of the bytes it
drops; it only advances the reader past them and returns nothing but the I/O status.

Thread Safety: `discard_line` keeps no global or static mutable state; it reads only through the
mutable borrow of `input`, so it is as thread-safe as the reader the caller passes in.

Blocking: `discard_line` blocks until `input` yields a newline, reaches end of file, or fails.

Panic Safety: `discard_line` contains no `unwrap`, `expect` or panicking macro; `consume` is only
given lengths of the buffer it just read.

Status Codes:
- `std::io::Error` from `fill_buf`, propagated with the `?` operator

ABI Version: `discard_line` is private to the presentation crate and is not part of any public or
binary interface.

Doc Lines: Each pass looks for a newline in the bytes the reader already buffers. If it finds one it
consumes through it and stops; otherwise it consumes the whole buffer and asks for more, until the
newline or the end of input arrives.

Parameters:
- `input` - the client's request stream, advanced past the discarded bytes

Return Value: `io::Result<()>`: `Ok(())` once the newline or the end of input has been consumed, or
the I/O error that stopped the read.

Side Effects: `discard_line` consumes bytes from `input`; it writes nothing and touches no other
state.

Performance Characteristics: `discard_line` is linear in the number of bytes it drops and allocates
nothing beyond the buffer the reader already owns.

Panics: None. `discard_line` does not panic.

Generics: `input` is `impl BufRead`, so each call is monomorphised for the concrete reader.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `discard_line` uses no `unsafe` code, so memory safety follows from the borrow checker
alone, whatever bytes the client sends.

Errors:
- `std::io::Error` from `fill_buf`, propagated with the `?` operator

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn discard_line(input: &mut impl BufRead) -> io::Result<()> {
    loop {
        let buf = input.fill_buf()?;
        if buf.is_empty() {
            return Ok(());
        }
        if let Some(end) = buf.iter().position(|&b| b == b'\n') {
            input.consume(end + 1);
            return Ok(());
        }
        let len = buf.len();
        input.consume(len);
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
- `std::io::Error` propagated from a fallible call inside the body with the `?` operator

ABI Version: `write_message` is crate-internal API of the bridge presentation crate; changing its
signature is a breaking change for its callers within the workspace.

Doc Lines: `write_message` is plain Rust with no platform-specific code and no foreign interface; it
behaves the same on every supported operating system. This keeps the behaviour of `write_message`
explicit for every caller in the bridge module. The bridge module exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Parameters:
- `output` - the output of type `&mut impl Write`, borrowed for the duration of the call
- `message` - the message of type `&Json`, borrowed for the duration of the call

Return Value: `io::Result<()>`, carrying `()` on success or `std::io::Error` when the operation is
refused.

Side Effects: `write_message` writes to an output stream supplied by the caller. This keeps the
behaviour of `write_message` explicit for every caller in the bridge module.

Performance Characteristics: The cost of `write_message` is dominated by I/O: it writes to and
flushes `output`. No background threads or caches are created by this item.

Panics: None. `write_message` does not panic.

Generics: `output` is `impl Write`, so each call is monomorphised for the concrete argument type.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `write_message` uses no `unsafe` code, so memory safety follows from the borrow checker
alone. This keeps the behaviour of `write_message` explicit for every caller in the bridge module.

Errors:
- `std::io::Error` propagated from a fallible call inside the body with the `?` operator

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
Purpose: Handles one JSON-RPC message and returns its response, or `None` for a notification or a
response sent by the client. It parses `text`, checks the JSON-RPC 2.0 envelope, dispatches
`initialize`, `ping`, `tools/list` and `tools/call`, answers any other method with a
method-not-found error, and maps every failure to a JSON-RPC error object. It sits in the
presentation layer, which turns CLI arguments and MCP messages into engine calls.

C Signature: `handle_line` is plain Rust with no foreign interface; it behaves the same on every
supported operating system.

Foreign Name: `handle_line` is not exported under any foreign name; `serve` calls it from Rust for
every request line it reads.

Ownership: `handle_line` borrows `engine` and `text` only for the duration of the call and returns
an owned response value, which the caller may keep, serialise or drop after the call ends.

Thread Safety: `handle_line` keeps no global or static mutable state of its own, so concurrent calls
are as safe as sharing the borrowed `Engine` between the calling threads.

Blocking: `handle_line` runs synchronously on the calling thread; a `tools/call` blocks until the
tool finishes.

Panic Safety: `handle_line` contains no `unwrap`, `expect` or panicking macro of its own; a panic
could only come from the tool code it runs.

Status Codes:
- `handle_line` returns no Rust error; parse failures, unknown methods, bad parameters and tool
  failures come back as JSON-RPC error objects or as tool results with `isError` set

ABI Version: `handle_line` is public API of the bridge presentation crate; changing its signature is
a breaking change for its callers within the workspace.

Doc Lines: A message without an `id` is a notification and gets no response, as JSON-RPC 2.0
requires; a message with a `result` or `error` but no `method` is a client response and is ignored.
An `initialize` request gets back the protocol revision the client asked for when the server speaks
it, and the newest revision the server speaks otherwise.

Parameters:
- `engine` - the engine that runs a `tools/call`
- `text` - one JSON-RPC message, already trimmed of its newline

Return Value: `Option<Json>`: the JSON-RPC response object, or `None` for a notification or a
response sent by the client.

Side Effects: `handle_line` runs the requested tool on the engine, whose tools read the workspace,
run git and read or write the local stores; the other methods have no side effects.

Performance Characteristics: Parsing the message and rendering the response are linear in their
sizes; a `tools/call` additionally costs whatever the requested tool costs.

Panics: None. `handle_line` does not call a panicking function itself.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Safety: `handle_line` uses no `unsafe` code, so memory safety follows from the borrow checker alone,
whatever the client sends.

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

Side Effects: `tool_result` reads and writes nothing outside memory and leaves its arguments
unchanged, so calling it twice with the same input gives the same result.

Performance Characteristics: `tool_result` runs in time linear in the size of its inputs and
allocates only the values it returns. No background threads or caches are created by this item.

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

Side Effects: `result_response` reads and writes nothing outside memory and leaves its arguments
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

Side Effects: `error_response` reads and writes nothing outside memory and leaves its arguments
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

/*
Purpose: The `tests` module holds the unit tests of `mcp_server_api.rs`:
`an_oversized_line_without_a_newline_is_discarded_and_the_next_line_survives`,
`a_line_of_exactly_the_limit_is_accepted_without_eating_the_next`,
`an_oversized_line_ending_at_end_of_input_reports_once_then_eof`. It is compiled only under
`cfg(test)`, so it is not part of the built library, and it reaches the private items of the file
through `use super::*`. Following the [test_code] rule, the test functions inside it carry no item
comments; their names say what they check. The tests build every value they need in memory, call the
items under test directly and compare the results with assertions, so a failure points at the exact
item and input that broke.

Exported Objects:
- `an_oversized_line_without_a_newline_is_discarded_and_the_next_line_survives` - a unit test of
  `mcp_server_api.rs`
- `a_line_of_exactly_the_limit_is_accepted_without_eating_the_next` - a unit test of
  `mcp_server_api.rs`
- `an_oversized_line_ending_at_end_of_input_reports_once_then_eof` - a unit test of
  `mcp_server_api.rs`

Foreign Surface: Not applicable: `tests` only holds `#[test]` functions that `cargo test` runs; it
is excluded from release builds and defines no foreign surface of its own; the items it exercises
document theirs on their own declarations in this file.

Dispatch Classes:
- `an_oversized_line_without_a_newline_is_discarded_and_the_next_line_survives` - a unit test of
  `mcp_server_api.rs`
- `a_line_of_exactly_the_limit_is_accepted_without_eating_the_next` - a unit test of
  `mcp_server_api.rs`
- `an_oversized_line_ending_at_end_of_input_reports_once_then_eof` - a unit test of
  `mcp_server_api.rs`

Contents:
- `an_oversized_line_without_a_newline_is_discarded_and_the_next_line_survives` - a unit test of
  `mcp_server_api.rs`
- `a_line_of_exactly_the_limit_is_accepted_without_eating_the_next` - a unit test of
  `mcp_server_api.rs`
- `an_oversized_line_ending_at_end_of_input_reports_once_then_eof` - a unit test of
  `mcp_server_api.rs`

Performance Considerations: The tests in `tests` work on small values built in memory and finish in
milliseconds; they are compiled and run only under `cargo test`, so they add nothing to the size or
the speed of release builds.

Error Handling: Each test in `tests` fails by panicking through an assertion or an `unwrap`, which
the test harness catches and reports with the test name; nothing in the module returns an error
value to any caller outside the harness.

Panic Safety: A test in `tests` panics on purpose when one of its assertions fails; that panic is
how the test harness reports the failure, and it never reaches production code because the module is
compiled only for tests.

Thread Safety: The test harness may run the tests in `tests` on several threads at once; each test
builds its own values, keeps them on its own stack and shares no mutable state with the other tests,
so the order in which they run never matters.

Dependencies:
- `super::*` - the items of the enclosing file that the tests exercise

Related Modules:
- `super::*` - the items of the enclosing file that the tests exercise

Architecture Layer: Presentation layer
Bounded Context: Bridge context
Team: Engine maintainers

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[cfg(test)]
mod tests {
    use super::*;

    /// Yields `left` bytes of `b'a'` without a newline, then `tail`, never holding more than one
    /// read's worth of data.
    struct Flood {
        left: usize,
        tail: &'static [u8],
    }

    impl Read for Flood {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.left > 0 {
                let n = buf.len().min(self.left);
                buf[..n].fill(b'a');
                self.left -= n;
                return Ok(n);
            }
            let n = buf.len().min(self.tail.len());
            buf[..n].copy_from_slice(&self.tail[..n]);
            self.tail = &self.tail[n..];
            Ok(n)
        }
    }

    #[test]
    fn an_oversized_line_without_a_newline_is_discarded_and_the_next_line_survives() {
        let mut input = io::BufReader::new(Flood {
            left: MAX_REQUEST_BYTES * 4,
            tail: b"\n{\"next\":1}\n",
        });
        assert!(matches!(
            read_request(&mut input).unwrap(),
            Incoming::Oversized
        ));
        match read_request(&mut input).unwrap() {
            Incoming::Line(line) => assert_eq!(line, b"{\"next\":1}\n"),
            _ => panic!("the line after an oversized one must be read intact"),
        }
        assert!(matches!(read_request(&mut input).unwrap(), Incoming::Eof));
    }

    #[test]
    fn a_line_of_exactly_the_limit_is_accepted_without_eating_the_next() {
        let mut data = vec![b'a'; MAX_REQUEST_BYTES];
        data.extend_from_slice(b"\nnext\n");
        let mut input = io::Cursor::new(data);
        match read_request(&mut input).unwrap() {
            Incoming::Line(line) => assert_eq!(line.len(), MAX_REQUEST_BYTES + 1),
            _ => panic!("a line at the limit is a request"),
        }
        match read_request(&mut input).unwrap() {
            Incoming::Line(line) => assert_eq!(line, b"next\n"),
            _ => panic!("the following line must survive"),
        }
    }

    #[test]
    fn an_oversized_line_ending_at_end_of_input_reports_once_then_eof() {
        let mut input = io::BufReader::new(Flood {
            left: MAX_REQUEST_BYTES + 10,
            tail: b"",
        });
        assert!(matches!(
            read_request(&mut input).unwrap(),
            Incoming::Oversized
        ));
        assert!(matches!(read_request(&mut input).unwrap(), Incoming::Eof));
    }
}
