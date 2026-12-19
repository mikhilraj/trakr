/*
Module Purpose: The `source_parser_service` module holds `SourceParser`. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the domain layer, which holds pure types and
rules and performs no I/O. It exports `SourceParser`. This keeps the behaviour of
`source_parser_service` explicit for every caller in the indexer module.

Contract Philosophy: `source_parser_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`source_parser_service` explicit for every caller in the indexer module. The indexer module walks
the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index.

Key Contracts:
- `SourceParser` - the source parser item
- `source_parser_service` applies the same rule on every call, independent of call order

Implementation Location: `source_parser_service` lives in
`sdk/crates/indexer/domain/src/interfaces/services/mod.rs`, inside the indexer domain crate. This
keeps the behaviour of `source_parser_service` explicit for every caller in the indexer module.

Usage Patterns: Call `source_parser_service` from the indexer services with already validated inputs
and use the result directly. This keeps the behaviour of `source_parser_service` explicit for every
caller in the indexer module. The indexer module walks the workspace, parses supported source files
with tree-sitter and records their symbols and references in the local index.

Design Principles: `source_parser_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`source_parser_service` explicit for every caller in the indexer module. The indexer module walks
the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index.

Related Modules: `SourceParser` - the source parser item. This keeps the behaviour of
`source_parser_service` explicit for every caller in the indexer module. The indexer module walks
the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod source_parser_service;

/*
Module Purpose: The `source_tree_service` module holds `SourceTree`. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the domain layer, which holds pure types and
rules and performs no I/O. It exports `SourceTree`. This keeps the behaviour of
`source_tree_service` explicit for every caller in the indexer module.

Contract Philosophy: `source_tree_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`source_tree_service` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Key Contracts:
- `SourceTree` - the source tree item
- `source_tree_service` applies the same rule on every call, independent of call order

Implementation Location: `source_tree_service` lives in
`sdk/crates/indexer/domain/src/interfaces/services/mod.rs`, inside the indexer domain crate. This
keeps the behaviour of `source_tree_service` explicit for every caller in the indexer module.

Usage Patterns: Call `source_tree_service` from the indexer services with already validated inputs
and use the result directly. This keeps the behaviour of `source_tree_service` explicit for every
caller in the indexer module. The indexer module walks the workspace, parses supported source files
with tree-sitter and records their symbols and references in the local index.

Design Principles: `source_tree_service` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`source_tree_service` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Related Modules: `SourceTree` - the source tree item. This keeps the behaviour of
`source_tree_service` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod source_tree_service;
