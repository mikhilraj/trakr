//! Idempotent merging of the MCP server entry into agent host configs, preserving every other
//! server and setting.

use shared_api_domain::{EngineError, Json};

use crate::models::value_objects::server_launch::ServerLaunch;

/*
Purpose: Adds or replaces `mcpServers.<name>` in a JSON config (Claude Code `.mcp.json`, Cursor
`mcp.json`). Other keys keep their order. It belongs to the bridge module, which exposes the engine
to coding agents through the command-line interface and the stdio MCP server. It sits in the domain
layer, which holds pure types and rules and performs no I/O.

Business Rules Applied:
- `merge_json_config` keeps the bridge module rules in one place so every caller applies them the
  same way
- `merge_json_config` stays deterministic for the same inputs so repeated agent requests give the
  same answer

Validation Steps:
1. Check `doc.as_object().is_none()` and take the early branch when it holds.
2. Check `servers.as_object().is_none()` and take the early branch when it holds.

Domain Errors:
- `EngineError` propagated from a fallible call inside the body with the `?` operator

Parameters:
- `existing` - the existing of type `Option<&str>`, taken by value
- `launch` - the launch of type `&ServerLaunch`, borrowed for the duration of the call

Returns: `Result<String, EngineError>`, carrying `String` on success or `EngineError` when the
operation is refused.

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
pub fn merge_json_config(
    existing: Option<&str>,
    launch: &ServerLaunch,
) -> Result<String, EngineError> {
    let mut doc = match existing.map(str::trim).filter(|t| !t.is_empty()) {
        Some(text) => Json::parse(text).map_err(|e| {
            EngineError::validation(format!("existing config is not valid JSON: {e}"))
        })?,
        None => Json::obj(Vec::<(String, Json)>::new()),
    };
    if doc.as_object().is_none() {
        return Err(EngineError::validation(
            "existing config is not a JSON object",
        ));
    }
    let mut servers = doc
        .get("mcpServers")
        .cloned()
        .unwrap_or_else(|| Json::obj(Vec::<(String, Json)>::new()));
    if servers.as_object().is_none() {
        return Err(EngineError::validation("`mcpServers` is not a JSON object"));
    }
    servers.insert(
        launch.name.clone(),
        Json::obj([
            ("command", Json::from(&launch.command)),
            ("args", Json::from(launch.args.clone())),
        ]),
    );
    doc.insert("mcpServers", servers);
    Ok(format!("{}\n", doc.to_pretty()))
}

/*
Purpose: The function `toml_string` computes the toml string result from its arguments. It belongs
to the bridge module, which exposes the engine to coding agents through the command-line interface
and the stdio MCP server. It sits in the domain layer, which holds pure types and rules and performs
no I/O.

Business Rules Applied:
- `toml_string` keeps the bridge module rules in one place so every caller applies them the same way
- `toml_string` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `(c as u32) < 0x20 => out.push_str(&format!("\\u` and take the early branch when it holds.

Domain Errors: None. `toml_string` is infallible and returns no `Result`.

Parameters:
- `value` - the value of type `&str`, borrowed for the duration of the call

Returns: `String`, owned by the caller. The caller owns the returned value and may keep it after
`toml_string` ends.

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
fn toml_string(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/*
Purpose: Adds or replaces the `(mcp_servers.<name>)` table of a Codex `config.toml`. It belongs to
the bridge module, which exposes the engine to coding agents through the command-line interface and
the stdio MCP server. It sits in the domain layer, which holds pure types and rules and performs no
I/O.

Business Rules Applied:
- `merge_codex_toml` keeps the bridge module rules in one place so every caller applies them the
  same way
- `merge_codex_toml` stays deterministic for the same inputs so repeated agent requests give the
  same answer

Validation Steps:
1. Check `let Some(start) = lines.iter().position(|l| l.trim() == header)` and take the early branch
  when it holds.
2. Check `!out.is_empty()` and take the early branch when it holds.
3. Check `end < lines.len()` and take the early branch when it holds.
4. Check `existing.trim().is_empty()` and take the early branch when it holds.

Domain Errors: None. `merge_codex_toml` is infallible and returns no `Result`.

Parameters:
- `existing` - the existing of type `Option<&str>`, taken by value
- `launch` - the launch of type `&ServerLaunch`, borrowed for the duration of the call

Returns: `String`, owned by the caller. The caller owns the returned value and may keep it after
`merge_codex_toml` ends.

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
pub fn merge_codex_toml(existing: Option<&str>, launch: &ServerLaunch) -> String {
    let header = format!("[mcp_servers.{}]", launch.name);
    let args = launch
        .args
        .iter()
        .map(|a| toml_string(a))
        .collect::<Vec<_>>()
        .join(", ");
    let block = format!(
        "{header}\ncommand = {}\nargs = [{args}]\n",
        toml_string(&launch.command)
    );
    let existing = existing.unwrap_or("");
    let lines: Vec<&str> = existing.lines().collect();
    if let Some(start) = lines.iter().position(|l| l.trim() == header) {
        let end = lines[start + 1..]
            .iter()
            .position(|l| l.trim_start().starts_with('['))
            .map_or(lines.len(), |p| start + 1 + p);
        let mut out = lines[..start].join("\n");
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&block);
        if end < lines.len() {
            out.push('\n');
            out.push_str(&lines[end..].join("\n"));
            out.push('\n');
        }
        out
    } else if existing.trim().is_empty() {
        block
    } else {
        format!("{}\n\n{block}", existing.trim_end())
    }
}

/*
Module Title: Bridge Domain Tests

Module Description: The `tests` module holds `launch`,
`json_merge_preserves_other_servers_and_is_idempotent`, `toml_merge_appends_then_replaces_in_place`.
It belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the domain layer, which holds pure types and rules
and performs no I/O.

Domain Responsibility:
- `tests` gathers the tests items of the bridge domain crate under one path
- `tests` keeps each tests item in its own file so every item has one home

Key Aggregates:
- `launch` - the launch item
- `json_merge_preserves_other_servers_and_is_idempotent` - the json merge preserves other servers
  and is idempotent item
- `toml_merge_appends_then_replaces_in_place` - the toml merge appends then replaces in place item

Business Rules:
- items under `tests` depend only on the layers below the domain layer
- each file under `tests` holds one primary item named after the file

Architecture Layer: Domain layer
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

    /*
    Purpose: Test `launch` checks that launch. It belongs to the bridge module, which exposes the
    engine to coding agents through the command-line interface and the stdio MCP server. It sits in
    the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `launch` keeps the bridge module rules in one place so every caller applies them the same way
    - `launch` stays deterministic for the same inputs so repeated agent requests give the same
      answer

    Validation Steps: None. `launch` relies on types that are already validated.

    Domain Errors: None. `launch` is infallible and returns no `Result`.

    Parameters: None. `launch` takes no arguments.

    Returns: `ServerLaunch`, owned by the caller. The caller owns the returned value and may keep it
    after `launch` ends.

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
    fn launch() -> ServerLaunch {
        ServerLaunch {
            name: "engine".into(),
            command: "/usr/local/bin/engine".into(),
            args: vec!["mcp".into(), "--root".into(), "/work/repo \"x\"".into()],
        }
    }

    /*
    Purpose: Test `json_merge_preserves_other_servers_and_is_idempotent` checks that json merge
    preserves other servers and is idempotent. It belongs to the bridge module, which exposes the
    engine to coding agents through the command-line interface and the stdio MCP server. It sits in
    the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `json_merge_preserves_other_servers_and_is_idempotent` keeps the bridge module rules in one
      place so every caller applies them the same way
    - `json_merge_preserves_other_servers_and_is_idempotent` stays deterministic for the same inputs
      so repeated agent requests give the same answer

    Validation Steps: None. `json_merge_preserves_other_servers_and_is_idempotent` relies on types
    that are already validated.

    Domain Errors: None. `json_merge_preserves_other_servers_and_is_idempotent` is infallible and
    returns no `Result`.

    Parameters: None. `json_merge_preserves_other_servers_and_is_idempotent` takes no arguments.

    Returns: None. `json_merge_preserves_other_servers_and_is_idempotent` returns unit and reports
    its outcome through its side effects.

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
    #[test]
    fn json_merge_preserves_other_servers_and_is_idempotent() {
        let existing = r#"{"mcpServers":{"other":{"command":"o"}},"theme":"dark"}"#;
        let merged = merge_json_config(Some(existing), &launch()).unwrap();
        let doc = Json::parse(&merged).unwrap();
        assert!(doc.get("mcpServers").unwrap().get("other").is_some());
        assert_eq!(doc.get("theme").and_then(Json::as_str), Some("dark"));
        let entry = doc.get("mcpServers").unwrap().get("engine").unwrap();
        assert_eq!(entry.get("args").unwrap().as_array().unwrap().len(), 3);
        assert_eq!(merge_json_config(Some(&merged), &launch()).unwrap(), merged);
        assert!(merge_json_config(Some("[1]"), &launch()).is_err());
        assert!(
            merge_json_config(None, &launch())
                .unwrap()
                .contains("\"engine\"")
        );
    }

    /*
    Purpose: Test `toml_merge_appends_then_replaces_in_place` checks that toml merge appends then
    replaces in place. It belongs to the bridge module, which exposes the engine to coding agents
    through the command-line interface and the stdio MCP server. It sits in the domain layer, which
    holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `toml_merge_appends_then_replaces_in_place` keeps the bridge module rules in one place so
      every caller applies them the same way
    - `toml_merge_appends_then_replaces_in_place` stays deterministic for the same inputs so
      repeated agent requests give the same answer

    Validation Steps: None. `toml_merge_appends_then_replaces_in_place` relies on types that are
    already validated.

    Domain Errors: None. `toml_merge_appends_then_replaces_in_place` is infallible and returns no
    `Result`.

    Parameters: None. `toml_merge_appends_then_replaces_in_place` takes no arguments.

    Returns: None. `toml_merge_appends_then_replaces_in_place` returns unit and reports its outcome
    through its side effects.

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
    #[test]
    fn toml_merge_appends_then_replaces_in_place() {
        let existing = "model = \"x\"\n\n[mcp_servers.other]\ncommand = \"o\"\n";
        let merged = merge_codex_toml(Some(existing), &launch());
        assert!(merged.starts_with("model = \"x\"\n\n[mcp_servers.other]"));
        assert!(merged.contains("[mcp_servers.engine]\ncommand = \"/usr/local/bin/engine\"\nargs = [\"mcp\", \"--root\", \"/work/repo \\\"x\\\"\"]\n"));
        assert_eq!(merge_codex_toml(Some(&merged), &launch()), merged);
        let with_tail = format!("{merged}\n[profiles.fast]\nmodel = \"y\"\n");
        let again = merge_codex_toml(Some(&with_tail), &launch());
        assert!(again.ends_with("[profiles.fast]\nmodel = \"y\"\n"));
        assert_eq!(again.matches("[mcp_servers.engine]").count(), 1);
    }
}
