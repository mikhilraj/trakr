/*
Purpose: How an agent host starts the stdio MCP server. It belongs to the bridge module, which
exposes the engine to coding agents through the command-line interface and the stdio MCP server. It
sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps the
behaviour of `ServerLaunch` explicit for every caller in the bridge module. The bridge module
exposes the engine to coding agents through the command-line interface and the stdio MCP server. The
surrounding crate sits in the domain layer, which holds pure types and rules and performs no I/O.

Immutability: `ServerLaunch` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Equality: `ServerLaunch` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `ServerLaunch` performs no validation of its own.

Business Rules:
- `ServerLaunch` keeps the bridge module rules in one place so every caller applies them the same
  way
- `ServerLaunch` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `ServerLaunch` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `ServerLaunch` has `name` (`String`), `command` (`String`), `args` (`Vec<String>`). Each
field is set once at construction and read through the value afterwards.

Methods:
- `ServerLaunch` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `ServerLaunch`
- `Clone` derived for `ServerLaunch`
- `PartialEq` derived for `ServerLaunch`
- `Eq` derived for `ServerLaunch`

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerLaunch {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
}
