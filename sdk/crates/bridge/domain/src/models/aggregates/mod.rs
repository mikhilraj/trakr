/*
Module Title: Bridge Domain Host Config

Module Description: Idempotent merging of the MCP server entry into agent host configs, preserving
every other server and setting. It belongs to the bridge module, which exposes the engine to coding
agents through the command-line interface and the stdio MCP server.

Domain Responsibility:
- `host_config` gathers the host config items of the bridge domain crate under one path
- `host_config` keeps each host config item in its own file so every item has one home

Key Aggregates:
- `merge_json_config` - the merge json config item
- `merge_codex_toml` - the merge codex toml item

Business Rules:
- items under `host_config` depend only on the layers below the domain layer
- each file under `host_config` holds one primary item named after the file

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
pub mod host_config;
