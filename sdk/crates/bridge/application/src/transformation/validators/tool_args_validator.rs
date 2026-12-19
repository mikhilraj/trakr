//! Typed, strict access to a tool's JSON arguments.

use shared_api_domain::{ByteBudget, EngineError, Json};

/*
Purpose: Arguments of one tool call; unknown keys and wrong types are `VALIDATION_FAILED`. It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the application layer, which orchestrates domain
rules and ports into use cases without touching storage directly. This keeps the behaviour of
`ToolArgs` explicit for every caller in the bridge module. The bridge module exposes the engine to
coding agents through the command-line interface and the stdio MCP server.

Validation Rules:
- `ToolArgs` performs no runtime validation; typed inputs carry every invariant

Validation Framework: `ToolArgs` performs no runtime validation of its own; the types of its inputs
already carry every invariant it needs, so invalid values cannot reach it.

Error Handling: `ToolArgs` itself has no failure mode; the operations that use it return `Result`
values with the engine error codes. This keeps the behaviour of `ToolArgs` explicit for every caller
in the bridge module.

Usage Context:
- called by the bridge presentation layer when a request needs tool args
- used in tests to exercise tool args without the full engine

Testing Support: `ToolArgs` needs no live service to test; tests build its inputs in memory and
compare the result directly. This keeps the behaviour of `ToolArgs` explicit for every caller in the
bridge module.

Thread Safety: `ToolArgs` holds plain owned data with no interior mutability, so it is `Send` and
`Sync` whenever its fields are and can be shared by reference safely.

Extensibility: `ToolArgs` has the extensibility expected of the bridge application layer and adds no
special behaviour of its own.

Fields Overview: `args` - the args, stored as `&'a Json`. This keeps the behaviour of `ToolArgs`
explicit for every caller in the bridge module.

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
pub struct ToolArgs<'a> {
    args: &'a Json,
}

impl<'a> ToolArgs<'a> {
    /*
    Purpose: The method `ToolArgs::new` constructs a new value. It belongs to the bridge module,
    which exposes the engine to coding agents through the command-line interface and the stdio MCP
    server. It sits in the application layer, which orchestrates domain rules and ports into use
    cases without touching storage directly.

    Parameters:
    - `args` - the args of type `&'a Json`, borrowed for the duration of the call
    - `allowed` - the allowed of type `&[&str]`, borrowed for the duration of the call

    Return Value: `Result<ToolArgs<'a>, EngineError>`, carrying `ToolArgs<'a>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `ToolArgs::new` ends.

    Rules Enforced:
    - Check `key != "max_bytes" && !allowed.contains(&key.as_str())` and take the early branch when
      it holds.

    Error Handling: `ToolArgs::new` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover.

    Side Effects: None. `ToolArgs::new` is pure.

    Panics: None. `ToolArgs::new` does not panic.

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
    pub fn new(args: &'a Json, allowed: &[&str]) -> Result<ToolArgs<'a>, EngineError> {
        match args {
            Json::Null => {}
            Json::Object(pairs) => {
                for (key, _) in pairs {
                    if key != "max_bytes" && !allowed.contains(&key.as_str()) {
                        return Err(EngineError::validation(format!("unknown argument `{key}`")));
                    }
                }
            }
            _ => return Err(EngineError::validation("arguments must be a JSON object")),
        }
        Ok(ToolArgs { args })
    }

    /*
    Purpose: The method `ToolArgs::value` computes the value result from its arguments. It belongs
    to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the application layer, which orchestrates domain
    rules and ports into use cases without touching storage directly.

    Parameters:
    - `key` - the key of type `&str`, borrowed for the duration of the call

    Return Value: `Option<&'a Json>`, which is `None` when there is nothing to return. The caller
    owns the returned value and may keep it after `ToolArgs::value` ends.

    Rules Enforced:
    - `ToolArgs::value` performs no runtime validation; typed inputs carry every invariant

    Error Handling: `ToolArgs::value` has no failure path that returns an error; inputs that cannot
    be handled fall back to a well-defined default value.

    Side Effects: None. `ToolArgs::value` is pure.

    Panics: None. `ToolArgs::value` does not panic.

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
    fn value(&self, key: &str) -> Option<&'a Json> {
        self.args.get(key).filter(|v| !v.is_null())
    }

    /*
    Purpose: The method `ToolArgs::string` computes the string result from its arguments. It belongs
    to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the application layer, which orchestrates domain
    rules and ports into use cases without touching storage directly.

    Parameters:
    - `key` - the key of type `&str`, borrowed for the duration of the call

    Return Value: `Result<Option<&'a str>, EngineError>`, carrying `Option<&'a str>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `ToolArgs::string` ends.

    Rules Enforced:
    - `ToolArgs::string` performs no runtime validation; typed inputs carry every invariant

    Error Handling: `ToolArgs::string` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover.

    Side Effects: None. `ToolArgs::string` is pure.

    Panics: None. `ToolArgs::string` does not panic.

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
    pub fn string(&self, key: &str) -> Result<Option<&'a str>, EngineError> {
        match self.value(key) {
            None => Ok(None),
            Some(v) => v
                .as_str()
                .map(Some)
                .ok_or_else(|| EngineError::validation(format!("`{key}` must be a string"))),
        }
    }

    /*
    Purpose: The method `ToolArgs::required_string` validates string. It belongs to the bridge
    module, which exposes the engine to coding agents through the command-line interface and the
    stdio MCP server. It sits in the application layer, which orchestrates domain rules and ports
    into use cases without touching storage directly.

    Parameters:
    - `key` - the key of type `&str`, borrowed for the duration of the call

    Return Value: `Result<&'a str, EngineError>`, carrying `&'a str` on success or `EngineError`
    when the operation is refused. The caller owns the returned value and may keep it after
    `ToolArgs::required_string` ends.

    Rules Enforced:
    - `ToolArgs::required_string` performs no runtime validation; typed inputs carry every invariant

    Error Handling: `ToolArgs::required_string` reports every failure as `EngineError` inside the
    returned `Result` and never panics on bad input; callers match on the error code to decide how
    to recover.

    Side Effects: None. `ToolArgs::required_string` is pure.

    Panics: None. `ToolArgs::required_string` does not panic.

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
    pub fn required_string(&self, key: &str) -> Result<&'a str, EngineError> {
        self.string(key)?
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| EngineError::validation(format!("`{key}` is required")))
    }

    /*
    Purpose: The method `ToolArgs::usize` computes the usize result from its arguments. It belongs
    to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the application layer, which orchestrates domain
    rules and ports into use cases without touching storage directly.

    Parameters:
    - `key` - the key of type `&str`, borrowed for the duration of the call

    Return Value: `Result<Option<usize>, EngineError>`, carrying `Option<usize>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `ToolArgs::usize` ends.

    Rules Enforced:
    - `ToolArgs::usize` performs no runtime validation; typed inputs carry every invariant

    Error Handling: `ToolArgs::usize` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover.

    Side Effects: None. `ToolArgs::usize` is pure.

    Panics: None. `ToolArgs::usize` does not panic.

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
    pub fn usize(&self, key: &str) -> Result<Option<usize>, EngineError> {
        match self.value(key) {
            None => Ok(None),
            Some(v) => v
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .map(Some)
                .ok_or_else(|| {
                    EngineError::validation(format!("`{key}` must be a non-negative integer"))
                }),
        }
    }

    /*
    Purpose: The method `ToolArgs::bool` computes the bool result from its arguments. It belongs to
    the bridge module, which exposes the engine to coding agents through the command-line interface
    and the stdio MCP server. It sits in the application layer, which orchestrates domain rules and
    ports into use cases without touching storage directly.

    Parameters:
    - `key` - the key of type `&str`, borrowed for the duration of the call

    Return Value: `Result<bool, EngineError>`, carrying `bool` on success or `EngineError` when the
    operation is refused. The caller owns the returned value and may keep it after `ToolArgs::bool`
    ends.

    Rules Enforced:
    - `ToolArgs::bool` performs no runtime validation; typed inputs carry every invariant

    Error Handling: `ToolArgs::bool` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover.

    Side Effects: None. `ToolArgs::bool` is pure.

    Panics: None. `ToolArgs::bool` does not panic.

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
    pub fn bool(&self, key: &str) -> Result<bool, EngineError> {
        match self.value(key) {
            None => Ok(false),
            Some(v) => v
                .as_bool()
                .ok_or_else(|| EngineError::validation(format!("`{key}` must be a boolean"))),
        }
    }

    /*
    Purpose: The method `ToolArgs::strings` computes the strings result from its arguments. It
    belongs to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the application layer, which orchestrates domain
    rules and ports into use cases without touching storage directly.

    Parameters:
    - `key` - the key of type `&str`, borrowed for the duration of the call

    Return Value: `Result<Vec<String>, EngineError>`, carrying `Vec<String>` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `ToolArgs::strings` ends.

    Rules Enforced:
    - `ToolArgs::strings` performs no runtime validation; typed inputs carry every invariant

    Error Handling: `ToolArgs::strings` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover.

    Side Effects: None. `ToolArgs::strings` is pure.

    Panics: None. `ToolArgs::strings` does not panic.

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
    pub fn strings(&self, key: &str) -> Result<Vec<String>, EngineError> {
        match self.value(key) {
            None => Ok(Vec::new()),
            Some(Json::String(s)) => Ok(vec![s.clone()]),
            Some(Json::Array(items)) => items
                .iter()
                .map(|i| {
                    i.as_str().map(str::to_string).ok_or_else(|| {
                        EngineError::validation(format!("`{key}` must be a list of strings"))
                    })
                })
                .collect(),
            Some(_) => Err(EngineError::validation(format!(
                "`{key}` must be a list of strings"
            ))),
        }
    }

    /*
    Purpose: The method `ToolArgs::budget` computes the budget result from its arguments. It belongs
    to the bridge module, which exposes the engine to coding agents through the command-line
    interface and the stdio MCP server. It sits in the application layer, which orchestrates domain
    rules and ports into use cases without touching storage directly.

    Parameters:
    - `key` - the key of type `&str`, borrowed for the duration of the call
    - `default` - the default of type `usize`, taken by value

    Return Value: `Result<ByteBudget, EngineError>`, carrying `ByteBudget` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `ToolArgs::budget` ends.

    Rules Enforced:
    - `ToolArgs::budget` performs no runtime validation; typed inputs carry every invariant

    Error Handling: `ToolArgs::budget` reports every failure as `EngineError` inside the returned
    `Result` and never panics on bad input; callers match on the error code to decide how to
    recover.

    Side Effects: None. `ToolArgs::budget` is pure.

    Panics: None. `ToolArgs::budget` does not panic.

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
    pub fn budget(&self, key: &str, default: usize) -> Result<ByteBudget, EngineError> {
        ByteBudget::new(self.usize(key)?.unwrap_or(default))
    }
}
