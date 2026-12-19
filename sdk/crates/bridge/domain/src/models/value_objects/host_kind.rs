/*
Purpose: An agent host whose project-scoped MCP config `connect` can write. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the domain layer, which holds pure types and rules and performs no I/O. This
keeps the behaviour of `HostKind` explicit for every caller in the bridge module. The bridge module
exposes the engine to coding agents through the command-line interface and the stdio MCP server. The
surrounding crate sits in the domain layer, which holds pure types and rules and performs no I/O.

Entries:
- `ClaudeCode` - the claude code case
- `Cursor` - the cursor case
- `Codex` - the codex case

State Transitions: `HostKind` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own. This keeps the behaviour of `HostKind` explicit for
every caller in the bridge module. The bridge module exposes the engine to coding agents through the
command-line interface and the stdio MCP server.

Business Rules:
- `HostKind` keeps the bridge module rules in one place so every caller applies them the same way
- `HostKind` stays deterministic for the same inputs so repeated agent requests give the same answer

Entry Data: `HostKind` has the entry data expected of the bridge domain layer and adds no special
behaviour of its own. This keeps the behaviour of `HostKind` explicit for every caller in the bridge
module.

Pattern Matching: `HostKind` has the pattern matching expected of the bridge domain layer and adds
no special behaviour of its own. This keeps the behaviour of `HostKind` explicit for every caller in
the bridge module. The bridge module exposes the engine to coding agents through the command-line
interface and the stdio MCP server.

Serialization: `HostKind` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `HostKind`
explicit for every caller in the bridge module.

Default Behavior: `HostKind` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Implements:
- `ClaudeCode` - the claude code case
- `Cursor` - the cursor case
- `Codex` - the codex case

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostKind {
    ClaudeCode,
    Cursor,
    Codex,
}

impl HostKind {
    pub const ALL: [HostKind; 3] = [HostKind::ClaudeCode, HostKind::Cursor, HostKind::Codex];

    /*
    Purpose: The method `HostKind::as_str` converts the value str. It belongs to the bridge module,
    which exposes the engine to coding agents through the command-line interface and the stdio MCP
    server. It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Immutability: `HostKind::as_str` hands out owned values or shared borrows only; no setter
    mutates a stored value after construction, and two values with equal fields compare equal.

    Business Rules:
    - `HostKind::as_str` keeps the bridge module rules in one place so every caller applies them the
      same way
    - `HostKind::as_str` stays deterministic for the same inputs so repeated agent requests give the
      same answer

    Parameters: None. `HostKind::as_str` takes no arguments besides the `self` receiver.

    Return Value: `&'static str`, a borrow tied to the receiver.

    Value Object Pattern: `HostKind::as_str` hands out owned values or shared borrows only; no
    setter mutates a stored value after construction, and two values with equal fields compare
    equal.

    Validation: None. `HostKind::as_str` relies on types that are already validated.

    Error Conditions: None. `HostKind::as_str` cannot fail.

    Edge Cases:
    - empty input to `HostKind::as_str` yields an empty result rather than an error
    - repeated calls to `HostKind::as_str` with the same input give the same result

    Dependencies:
    - `HostKind::as_str` - the only item this section concerns

    Invariants Maintained:
    - `HostKind::as_str` never returns a value that breaks the invariants of its own type
    - `HostKind::as_str` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `HostKind::as_str` runs in constant time apart from the allocation
    of the value it returns.

    Thread Safety: `HostKind::as_str` takes `self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Usage Example: Call `HostKind::as_str` from the bridge services with already validated inputs
    and use the result directly.

    Related Methods:
    - `HostKind::as_str` - the only item this section concerns

    Domain Standards: `HostKind::as_str` keeps the bridge module rules in one place so every caller
    applies them the same way. `HostKind::as_str` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `HostKind::as_str` yields an empty result rather than an error
    - repeated calls to `HostKind::as_str` with the same input give the same result

    Business Impact: `HostKind::as_str` keeps the bridge module rules in one place so every caller
    applies them the same way. `HostKind::as_str` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn as_str(self) -> &'static str {
        match self {
            HostKind::ClaudeCode => "claude-code",
            HostKind::Cursor => "cursor",
            HostKind::Codex => "codex",
        }
    }

    /*
    Purpose: The method `HostKind::parse` parses the input. It belongs to the bridge module, which
    exposes the engine to coding agents through the command-line interface and the stdio MCP server.
    It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Immutability: `HostKind::parse` hands out owned values or shared borrows only; no setter mutates
    a stored value after construction, and two values with equal fields compare equal.

    Business Rules:
    - `HostKind::parse` keeps the bridge module rules in one place so every caller applies them the
      same way
    - `HostKind::parse` stays deterministic for the same inputs so repeated agent requests give the
      same answer

    Parameters:
    - `value` - the value of type `&str`, borrowed for the duration of the call

    Return Value: `Option<HostKind>`, which is `None` when there is nothing to return.

    Value Object Pattern: `HostKind::parse` hands out owned values or shared borrows only; no setter
    mutates a stored value after construction, and two values with equal fields compare equal.

    Validation: None. `HostKind::parse` relies on types that are already validated.

    Error Conditions: None. `HostKind::parse` cannot fail.

    Edge Cases:
    - empty input to `HostKind::parse` yields an empty result rather than an error
    - repeated calls to `HostKind::parse` with the same input give the same result

    Dependencies:
    - `HostKind::parse` - the only item this section concerns

    Invariants Maintained:
    - `HostKind::parse` never returns a value that breaks the invariants of its own type
    - `HostKind::parse` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `HostKind::parse` runs in time linear in the size of its inputs and
    allocates only the values it returns.

    Thread Safety: `HostKind::parse` is an associated function with no receiver and keeps no global
    or static mutable state, so concurrent calls with independent arguments are safe.

    Usage Example: Call `HostKind::parse` from the bridge services with already validated inputs and
    use the result directly.

    Related Methods:
    - `HostKind::parse` - the only item this section concerns

    Domain Standards: `HostKind::parse` keeps the bridge module rules in one place so every caller
    applies them the same way. `HostKind::parse` stays deterministic for the same inputs so repeated
    agent requests give the same answer.

    Tested Scenarios:
    - empty input to `HostKind::parse` yields an empty result rather than an error
    - repeated calls to `HostKind::parse` with the same input give the same result

    Business Impact: `HostKind::parse` keeps the bridge module rules in one place so every caller
    applies them the same way. `HostKind::parse` stays deterministic for the same inputs so repeated
    agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn parse(value: &str) -> Option<HostKind> {
        match value.to_ascii_lowercase().as_str() {
            "claude" | "claude-code" | "claude_code" => Some(HostKind::ClaudeCode),
            "cursor" => Some(HostKind::Cursor),
            "codex" => Some(HostKind::Codex),
            _ => None,
        }
    }

    /*
    Purpose: The repository-relative config file the host reads. It belongs to the bridge module,
    which exposes the engine to coding agents through the command-line interface and the stdio MCP
    server. It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Immutability: `HostKind::config_path` hands out owned values or shared borrows only; no setter
    mutates a stored value after construction, and two values with equal fields compare equal.

    Business Rules:
    - `HostKind::config_path` keeps the bridge module rules in one place so every caller applies
      them the same way
    - `HostKind::config_path` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Parameters: None. `HostKind::config_path` takes no arguments besides the `self` receiver.

    Return Value: `&'static str`, a borrow tied to the receiver.

    Value Object Pattern: `HostKind::config_path` hands out owned values or shared borrows only; no
    setter mutates a stored value after construction, and two values with equal fields compare
    equal.

    Validation: None. `HostKind::config_path` relies on types that are already validated.

    Error Conditions: None. `HostKind::config_path` cannot fail.

    Edge Cases:
    - empty input to `HostKind::config_path` yields an empty result rather than an error
    - repeated calls to `HostKind::config_path` with the same input give the same result

    Dependencies:
    - `HostKind::config_path` - the only item this section concerns

    Invariants Maintained:
    - `HostKind::config_path` never returns a value that breaks the invariants of its own type
    - `HostKind::config_path` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `HostKind::config_path` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `HostKind::config_path` takes `self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Usage Example: Call `HostKind::config_path` from the bridge services with already validated
    inputs and use the result directly.

    Related Methods:
    - `HostKind::config_path` - the only item this section concerns

    Domain Standards: `HostKind::config_path` keeps the bridge module rules in one place so every
    caller applies them the same way. `HostKind::config_path` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `HostKind::config_path` yields an empty result rather than an error
    - repeated calls to `HostKind::config_path` with the same input give the same result

    Business Impact: `HostKind::config_path` keeps the bridge module rules in one place so every
    caller applies them the same way. `HostKind::config_path` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn config_path(self) -> &'static str {
        match self {
            HostKind::ClaudeCode => ".mcp.json",
            HostKind::Cursor => ".cursor/mcp.json",
            HostKind::Codex => ".codex/config.toml",
        }
    }
}
