/*
Purpose: Package ecosystems whose lockfiles the dependency docs engine reads. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
pub mod ecosystem;

/*
Purpose: Kinds of references between symbols. It belongs to the shared-contracts module, which holds
the shared wire contracts every crate agrees on - identity, limits, the MCP tool catalog, JSON
encoding and the engine error codes.
*/
pub mod edge_kind;

/*
Purpose: The five indexed source languages. It belongs to the shared-contracts module, which holds
the shared wire contracts every crate agrees on - identity, limits, the MCP tool catalog, JSON
encoding and the engine error codes.
*/
pub mod language;

/*
Purpose: Kinds of definitions extracted from source. It belongs to the shared-contracts module,
which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
catalog, JSON encoding and the engine error codes.
*/
pub mod symbol_kind;
