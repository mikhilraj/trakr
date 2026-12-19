//! Folder infrastructure: fold regions from the syntax tree, workspace reads and the SQLite
//! fold store.

/*
Purpose: The `adapters` module declares `ast_fold_region_adapter`, `fs_workspace_adapter`. It
belongs to the folder module, which folds source files into token-budgeted outlines that an agent
can expand back to the exact original text. It sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git. Its submodules are
`ast_fold_region_adapter`, `fs_workspace_adapter`. This keeps the behaviour of `adapters` explicit
for every caller in the folder module.

Actors:
- `ast_fold_region_adapter` - the ast fold region adapter submodule
- `fs_workspace_adapter` - the fs workspace adapter submodule

Message Types:
- `ast_fold_region_adapter` - the ast fold region adapter submodule
- `fs_workspace_adapter` - the fs workspace adapter submodule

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
Purpose: The `repositories` module declares `sqlite_fold_repository`. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the infrastructure layer, which implements domain ports against
SQLite, the filesystem, tree-sitter and git. Its submodules are `sqlite_fold_repository`. This keeps
the behaviour of `repositories` explicit for every caller in the folder module.

Actors:
- `sqlite_fold_repository` - the sqlite fold repository submodule

Message Types:
- `sqlite_fold_repository` - the sqlite fold repository submodule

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

pub use adapters::ast_fold_region_adapter::AstFoldRegionAdapter;
pub use adapters::fs_workspace_adapter::FsWorkspaceAdapter;
pub use repositories::sqlite_fold_repository::SqliteFoldRepository;
