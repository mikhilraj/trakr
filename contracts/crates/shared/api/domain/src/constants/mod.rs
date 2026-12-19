/*
Purpose: Product literals that appear on the wire, on disk or in the environment. Every other text
derives from these constants.
*/
pub mod identity;

/*
Purpose: Byte limits and defaults shared by every module. It belongs to the shared-contracts module,
which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
catalog, JSON encoding and the engine error codes.
*/
pub mod limits;

/*
Purpose: The stdio MCP tool contract - the eight tool names and their input schemas.
*/
pub mod mcp_tools;
