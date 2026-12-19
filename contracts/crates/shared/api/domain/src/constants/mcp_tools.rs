//! The stdio MCP tool contract: the eight tool names and their input schemas.

use crate::wire::json::Json;

pub const TOOL_INDEX: &str = "trakr_index";
pub const TOOL_SEARCH: &str = "trakr_search";
pub const TOOL_REPO_MAP: &str = "trakr_repo_map";
pub const TOOL_IMPACT: &str = "trakr_impact";
pub const TOOL_FOLD: &str = "trakr_fold";
pub const TOOL_EXPAND: &str = "trakr_expand";
pub const TOOL_DEPS_DOCS: &str = "trakr_deps_docs";
pub const TOOL_SPILL_SEARCH: &str = "trakr_spill_search";

/// Every tool name, in catalog order.
pub const ALL_TOOLS: [&str; 8] = [
    TOOL_INDEX,
    TOOL_SEARCH,
    TOOL_REPO_MAP,
    TOOL_IMPACT,
    TOOL_FOLD,
    TOOL_EXPAND,
    TOOL_DEPS_DOCS,
    TOOL_SPILL_SEARCH,
];

/*
Purpose: The function `prop` computes the prop result from its arguments. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.

Parameters:
- `kind` - the kind of type `&str`, borrowed for the duration of the call
- `description` - the description of type `&str`, borrowed for the duration of the call

Returns: `Json`, owned by the caller.
*/
fn prop(kind: &str, description: &str) -> Json {
    Json::obj([
        ("type", Json::from(kind)),
        ("description", Json::from(description)),
    ])
}

/*
Purpose: The function `string_list` computes the string list result from its arguments. It belongs
to the shared-contracts module, which holds the shared wire contracts every crate agrees on -
identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

Parameters:
- `description` - the description of type `&str`, borrowed for the duration of the call

Returns: `Json`, owned by the caller.
*/
fn string_list(description: &str) -> Json {
    Json::obj([
        ("type", Json::from("array")),
        ("items", Json::obj([("type", Json::from("string"))])),
        ("description", Json::from(description)),
    ])
}

/*
Purpose: The function `schema` computes the schema result from its arguments. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.

Parameters:
- `properties` - the properties of type `Vec<(&str, Json)>`, taken by value
- `required` - the required of type `&[&str]`, borrowed for the duration of the call

Returns: `Json`, owned by the caller.
*/
fn schema(mut properties: Vec<(&str, Json)>, required: &[&str]) -> Json {
    properties.push((
        "max_bytes",
        prop(
            "integer",
            "Inline result limit in bytes; a larger result is stored in the spill store and replaced by a summary plus a spill_id.",
        ),
    ));
    Json::obj([
        ("type", Json::from("object")),
        ("properties", Json::obj(properties)),
        ("required", Json::arr(required.iter().copied())),
        ("additionalProperties", Json::Bool(false)),
    ])
}

/*
Purpose: The function `tool` computes the tool result from its arguments. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.

Parameters:
- `name` - the name of type `&str`, borrowed for the duration of the call
- `description` - the description of type `&str`, borrowed for the duration of the call
- `input_schema` - the input schema of type `Json`, taken by value

Returns: `Json`, owned by the caller.
*/
fn tool(name: &str, description: &str, input_schema: Json) -> Json {
    Json::obj([
        ("name", Json::from(name)),
        ("description", Json::from(description)),
        ("inputSchema", input_schema),
    ])
}

/*
Purpose: The `tools/list` catalog. It belongs to the shared-contracts module, which holds the shared
wire contracts every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and the
engine error codes.

Returns: `Json`, owned by the caller.
*/
pub fn tool_catalog() -> Json {
    Json::arr([
        tool(
            TOOL_INDEX,
            "Incrementally index the repository (Rust, TypeScript, Python, Kotlin, Swift) into the local SQLite graph. Unchanged files are skipped by content hash.",
            schema(
                vec![(
                    "force",
                    prop("boolean", "Re-parse every file even when unchanged."),
                )],
                &[],
            ),
        ),
        tool(
            TOOL_SEARCH,
            "Full-text search over indexed symbol names, signatures, doc comments and paths.",
            schema(
                vec![
                    (
                        "query",
                        prop("string", "Words or identifier fragments to match."),
                    ),
                    (
                        "limit",
                        prop("integer", "Maximum hits (default 20, max 200)."),
                    ),
                    (
                        "kind",
                        prop(
                            "string",
                            "Only this symbol kind, e.g. function, method, class, test.",
                        ),
                    ),
                    (
                        "language",
                        prop(
                            "string",
                            "Only this language: rust, typescript, python, kotlin or swift.",
                        ),
                    ),
                ],
                &["query"],
            ),
        ),
        tool(
            TOOL_REPO_MAP,
            "Render a byte-budgeted map of the most relevant files and signatures, ranked by Personalized PageRank over the call graph and seeded by the files and symbols in focus.",
            schema(
                vec![
                    (
                        "focus_files",
                        string_list("Repository-relative paths to center the ranking on."),
                    ),
                    (
                        "focus_symbols",
                        string_list("Symbol names to center the ranking on."),
                    ),
                    (
                        "byte_budget",
                        prop("integer", "Maximum size of the rendered map in bytes."),
                    ),
                ],
                &[],
            ),
        ),
        tool(
            TOOL_IMPACT,
            "Map a git diff to the changed symbols, walk reverse call edges to the blast radius and select the affected tests.",
            schema(
                vec![
                    (
                        "diff",
                        prop(
                            "string",
                            "worktree (default: staged + unstaged vs HEAD), unstaged, staged, or a revision range such as main..HEAD.",
                        ),
                    ),
                    (
                        "depth",
                        prop(
                            "integer",
                            "Reverse-call depth of the blast radius (default 3, max 8).",
                        ),
                    ),
                ],
                &[],
            ),
        ),
        tool(
            TOOL_FOLD,
            "Fold a file to a byte budget: target symbols and their direct neighbors stay verbatim, unrelated function bodies collapse into reversible one-line stubs.",
            schema(
                vec![
                    (
                        "path",
                        prop("string", "Repository-relative path of the file to fold."),
                    ),
                    (
                        "symbols",
                        string_list(
                            "Target symbol names kept unfolded with their direct neighbors.",
                        ),
                    ),
                    (
                        "byte_budget",
                        prop("integer", "Maximum size of the folded file in bytes."),
                    ),
                ],
                &["path"],
            ),
        ),
        tool(
            TOOL_EXPAND,
            "Restore folded regions byte-exact by fold id, or unsplice every stub found in a folded text. Fails with FOLD_STALE when the file changed since folding.",
            schema(
                vec![
                    ("ids", string_list("Fold ids to restore.")),
                    (
                        "text",
                        prop(
                            "string",
                            "Folded text whose stubs should be replaced by the original code.",
                        ),
                    ),
                ],
                &[],
            ),
        ),
        tool(
            TOOL_DEPS_DOCS,
            "Offline, lockfile-exact dependency docs: list locked packages, or extract the public API of one locked package from local sources (cargo registry, node_modules, site-packages, Gradle caches, SwiftPM checkouts).",
            schema(
                vec![
                    (
                        "package",
                        prop("string", "Package name; omit to list the locked packages."),
                    ),
                    (
                        "version",
                        prop("string", "Exact version when several are locked."),
                    ),
                    (
                        "ecosystem",
                        prop("string", "cargo, npm, pypi, gradle or swiftpm."),
                    ),
                    (
                        "query",
                        prop("string", "Rank API items matching these words first."),
                    ),
                    (
                        "byte_budget",
                        prop("integer", "Maximum size of the rendered docs in bytes."),
                    ),
                ],
                &[],
            ),
        ),
        tool(
            TOOL_SPILL_SEARCH,
            "Search or page through tool results that spilled into the local FTS5 spill store.",
            schema(
                vec![
                    (
                        "spill_id",
                        prop("string", "Spill handle returned by a spilled result."),
                    ),
                    (
                        "query",
                        prop("string", "Full-text query over spilled pages."),
                    ),
                    (
                        "page",
                        prop("integer", "Page number (0-based) to read from spill_id."),
                    ),
                    ("limit", prop("integer", "Maximum hits (default 20).")),
                ],
                &[],
            ),
        ),
    ])
}

/*
Purpose: The `tests` module holds `catalog_lists_eight_tools_with_object_schemas`. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
#[cfg(test)]
mod tests {
    use super::*;

    /*
    Purpose: Test `catalog_lists_eight_tools_with_object_schemas` checks that catalog lists eight
    tools with object schemas. It belongs to the shared-contracts module, which holds the shared
    wire contracts every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and
    the engine error codes.
    */
    #[test]
    fn catalog_lists_eight_tools_with_object_schemas() {
        let catalog = tool_catalog();
        let tools = catalog.as_array().unwrap();
        assert_eq!(tools.len(), ALL_TOOLS.len());
        for (tool, name) in tools.iter().zip(ALL_TOOLS) {
            assert_eq!(tool.get("name").and_then(Json::as_str), Some(name));
            let schema = tool.get("inputSchema").unwrap();
            assert_eq!(schema.get("type").and_then(Json::as_str), Some("object"));
            assert!(schema.get("properties").unwrap().get("max_bytes").is_some());
        }
    }
}
