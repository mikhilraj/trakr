//! Shared wire contract of the engine: the JSON codec, the error-code registry, the language,
//! symbol, edge and ecosystem vocabularies, byte budgets and the MCP tool catalog.
//! Pure standard library, no third-party crate.

/*
Purpose: The `constants` module declares `identity`, `limits`, `mcp_tools`. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
pub mod constants;

/*
Purpose: The `enums` module declares `ecosystem`, `edge_kind`, `language`, `symbol_kind`. It belongs
to the shared-contracts module, which holds the shared wire contracts every crate agrees on -
identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
pub mod enums;

/*
Purpose: The `errors` module declares `engine_error`. It belongs to the shared-contracts module,
which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
catalog, JSON encoding and the engine error codes.
*/
pub mod errors;

/*
Purpose: The `primitives` module declares `byte_budget`, `byte_span`, `content_hash`. It belongs to
the shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
pub mod primitives;

/*
Purpose: The `wire` module declares `json`. It belongs to the shared-contracts module, which holds
the shared wire contracts every crate agrees on - identity, limits, the MCP tool catalog, JSON
encoding and the engine error codes.
*/
pub mod wire;

pub use constants::identity;
pub use constants::limits;
pub use constants::mcp_tools;
pub use enums::ecosystem::Ecosystem;
pub use enums::edge_kind::EdgeKind;
pub use enums::language::Language;
pub use enums::symbol_kind::SymbolKind;
pub use errors::engine_error::{EngineError, ErrorCode};
pub use primitives::byte_budget::ByteBudget;
pub use primitives::byte_span::ByteSpan;
pub use primitives::content_hash::ContentHash;
pub use wire::json::{Json, JsonError};
