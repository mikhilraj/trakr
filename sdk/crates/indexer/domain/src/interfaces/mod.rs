/*
Module Purpose: The `repositories` module declares `index_repository`. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the domain layer, which holds pure types and
rules and performs no I/O. Its submodules are `index_repository`. This keeps the behaviour of
`repositories` explicit for every caller in the indexer module.

Contract Philosophy: `repositories` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`repositories` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Key Contracts:
- `index_repository` - the index repository submodule
- `repositories` applies the same rule on every call, independent of call order

Implementation Location: `repositories` lives in `sdk/crates/indexer/domain/src/interfaces/mod.rs`,
inside the indexer domain crate. This keeps the behaviour of `repositories` explicit for every
caller in the indexer module.

Usage Patterns: Call `repositories` from the indexer services with already validated inputs and use
the result directly. This keeps the behaviour of `repositories` explicit for every caller in the
indexer module. The indexer module walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index.

Design Principles: `repositories` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`repositories` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Related Modules: `index_repository` - the index repository submodule. This keeps the behaviour of
`repositories` explicit for every caller in the indexer module. The indexer module walks the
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
pub mod repositories;

/*
Module Purpose: The `services` module declares `source_parser_service`, `source_tree_service`. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the domain
layer, which holds pure types and rules and performs no I/O. Its submodules are
`source_parser_service`, `source_tree_service`.

Contract Philosophy: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the indexer module. The indexer module walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.

Key Contracts:
- `source_parser_service` - the source parser service submodule
- `source_tree_service` - the source tree service submodule

Implementation Location: `services` lives in `sdk/crates/indexer/domain/src/interfaces/mod.rs`,
inside the indexer domain crate. This keeps the behaviour of `services` explicit for every caller in
the indexer module.

Usage Patterns: Call `services` from the indexer services with already validated inputs and use the
result directly. This keeps the behaviour of `services` explicit for every caller in the indexer
module. The indexer module walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Design Principles: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the indexer module. The indexer module walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.

Related Modules: `source_parser_service` - the source parser service submodule.
`source_tree_service` - the source tree service submodule. This keeps the behaviour of `services`
explicit for every caller in the indexer module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod services;
