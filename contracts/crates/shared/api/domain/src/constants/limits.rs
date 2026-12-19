//! Byte limits and defaults shared by every module.

/// The smallest byte budget any tool accepts.
pub const MIN_BYTE_BUDGET: usize = 256;

/// Default byte budget of a repo map.
pub const DEFAULT_MAP_BYTES: usize = 8_192;

/// Default byte budget of a folded file.
pub const DEFAULT_FOLD_BYTES: usize = 12_288;

/// Default byte budget of a dependency docs page.
pub const DEFAULT_DOCS_BYTES: usize = 12_288;

/// Default size above which a tool result spills into the FTS5 spill store.
pub const DEFAULT_SPILL_MAX_BYTES: usize = 24_576;

/// Size of one spill page.
pub const SPILL_PAGE_BYTES: usize = 4_096;

/// Size of the summary kept inline when a result spills.
pub const SPILL_SUMMARY_BYTES: usize = 1_536;

/// Source files above this size are skipped by the indexer.
pub const MAX_SOURCE_FILE_BYTES: u64 = 2 * 1024 * 1024;

/// Maximum nesting accepted by the JSON parser.
pub const JSON_MAX_DEPTH: usize = 128;

/// Maximum size of one stdio MCP request line.
pub const MAX_REQUEST_BYTES: usize = 8 * 1024 * 1024;

/// Default and maximum number of search hits.
pub const DEFAULT_SEARCH_LIMIT: usize = 20;
pub const MAX_SEARCH_LIMIT: usize = 200;

/// Default and maximum depth of the reverse-call walk of an impact analysis.
pub const DEFAULT_IMPACT_DEPTH: usize = 3;
pub const MAX_IMPACT_DEPTH: usize = 8;

/// Caps on the dependency sources scanned for one package.
pub const MAX_DEPENDENCY_FILES: usize = 600;
pub const MAX_DEPENDENCY_SOURCE_BYTES: u64 = 16 * 1024 * 1024;

/// Longest signature kept for a symbol, in bytes.
pub const MAX_SIGNATURE_BYTES: usize = 240;

/// Longest doc comment kept for a symbol, in bytes.
pub const MAX_DOC_BYTES: usize = 800;
