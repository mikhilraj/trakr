//! Product literals that appear on the wire, on disk or in the environment.
//! Every other text derives from these constants.

/// The binary, the MCP server name and the host-config entry key.
pub const PRODUCT_NAME: &str = "trakr";

/// The per-repository state directory holding the SQLite index.
pub const STATE_DIR: &str = ".trakr";

/// The SQLite database file inside [`STATE_DIR`].
pub const INDEX_DB_FILE: &str = "index.db";

/// The tag every fold stub carries: `// [<FOLD_TAG> <id> · <n> lines · <signature>]`.
pub const FOLD_TAG: &str = "trakr:fold";

/// Overrides the Cargo home (registry sources) for offline dependency docs.
pub const ENV_CARGO_HOME: &str = "TRAKR_CARGO_HOME";

/// Overrides the Gradle user home for offline dependency docs.
pub const ENV_GRADLE_HOME: &str = "TRAKR_GRADLE_HOME";

/// A local directory of unpacked Gradle dependency sources.
pub const ENV_GRADLE_SOURCES: &str = "TRAKR_GRADLE_SOURCES";

/// The product version reported to MCP clients.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
