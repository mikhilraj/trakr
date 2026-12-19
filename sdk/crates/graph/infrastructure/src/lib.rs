//! Graph infrastructure: loads the symbol graph from the index database and reads git diffs.

/*
Purpose: The `adapters` module declares `git_diff_adapter`. It belongs to the graph module, which
turns indexed definitions and references into a weighted symbol graph that powers the ranked repo
map and change impact reports. It sits in the infrastructure layer, which implements domain ports
against SQLite, the filesystem, tree-sitter and git. Its submodules are `git_diff_adapter`. This
keeps the behaviour of `adapters` explicit for every caller in the graph module.

Actors:
- `git_diff_adapter` - the git diff adapter submodule

Message Types:
- `git_diff_adapter` - the git diff adapter submodule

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
Purpose: The `repositories` module declares `sqlite_graph_repository`. It belongs to the graph
module, which turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports. It sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git. Its submodules are
`sqlite_graph_repository`. This keeps the behaviour of `repositories` explicit for every caller in
the graph module.

Actors:
- `sqlite_graph_repository` - the sqlite graph repository submodule

Message Types:
- `sqlite_graph_repository` - the sqlite graph repository submodule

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

pub use adapters::git_diff_adapter::GitDiffAdapter;
pub use repositories::sqlite_graph_repository::SqliteGraphRepository;
