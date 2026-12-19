//! Indexer infrastructure: Tree-sitter extraction, the gitignore-aware source walker and the
//! SQLite FTS5 index store that owns the per-repository database.

/*
Purpose: The `adapters` module declares `fs_source_tree_adapter`, `tree_sitter_parser_adapter`. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the
infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter and
git. Its submodules are `fs_source_tree_adapter`, `tree_sitter_parser_adapter`. This keeps the
behaviour of `adapters` explicit for every caller in the indexer module.

Actors:
- `fs_source_tree_adapter` - the fs source tree adapter submodule
- `tree_sitter_parser_adapter` - the tree sitter parser adapter submodule

Message Types:
- `fs_source_tree_adapter` - the fs source tree adapter submodule
- `tree_sitter_parser_adapter` - the tree sitter parser adapter submodule

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod adapters;

/*
Purpose: The `repositories` module declares `sqlite_index_repository`. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git. Its submodules are
`sqlite_index_repository`. This keeps the behaviour of `repositories` explicit for every caller in
the indexer module.

Actors:
- `sqlite_index_repository` - the sqlite index repository submodule

Message Types:
- `sqlite_index_repository` - the sqlite index repository submodule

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

pub use adapters::fs_source_tree_adapter::FsSourceTreeAdapter;
pub use adapters::tree_sitter_parser_adapter::{TreeSitterParserAdapter, is_test_path};
pub use repositories::sqlite_index_repository::{
    SqliteIndexRepository, fts_query, open_index_db, sqlite_error,
};
