/*
Purpose: A small, strict JSON codec (RFC 8259) for the stdio MCP wire and the tool payloads.
Objects keep their insertion order so rendered results stay stable and diffable. Parsing is bounded
by `crate::limits::JSON_MAX_DEPTH` to reject hostile nesting.
*/
pub mod json;
