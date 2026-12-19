/*
Purpose: A byte budget bounds every rendered result (repo map, fold, docs, tool output). It belongs
to the shared-contracts module, which holds the shared wire contracts every crate agrees on -
identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
pub mod byte_budget;

/*
Purpose: A half-open byte range `(start, end)` into a source file. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
pub mod byte_span;

/*
Purpose: A content fingerprint for change detection and content-addressed handles.  FNV-1a over the
bytes, folded with the length; deterministic across runs and platforms. It detects edits, not
adversarial collisions.
*/
pub mod content_hash;
