/*
Module Purpose: The `index_repository` module holds `IndexChange`, `IndexRepository`. It belongs to
the indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the domain layer, which holds
pure types and rules and performs no I/O. It exports `IndexChange`, `IndexRepository`.

Contract Philosophy: `index_repository` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`index_repository` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Key Contracts:
- `IndexChange` - the index change item
- `IndexRepository` - the index repository item

Implementation Location: `index_repository` lives in
`sdk/crates/indexer/domain/src/interfaces/repositories/mod.rs`, inside the indexer domain crate.
This keeps the behaviour of `index_repository` explicit for every caller in the indexer module.

Usage Patterns: Call `index_repository` from the indexer services with already validated inputs and
use the result directly. This keeps the behaviour of `index_repository` explicit for every caller in
the indexer module. The indexer module walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index.

Design Principles: `index_repository` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`index_repository` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Related Modules: `IndexChange` - the index change item. `IndexRepository` - the index repository
item. This keeps the behaviour of `index_repository` explicit for every caller in the indexer
module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod index_repository;
