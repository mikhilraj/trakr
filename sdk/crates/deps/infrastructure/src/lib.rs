//! Deps infrastructure: lockfile reads, offline discovery of locked package sources in the
//! local caches, and Tree-sitter extraction of their public API.

/*
Purpose: The `adapters` module declares `fs_project_files_adapter`,
`local_dependency_sources_adapter`, `tree_sitter_api_extractor_adapter`. It belongs to the deps
module, which resolves lockfile-exact dependency versions and serves their documentation from local
package caches without network access. It sits in the infrastructure layer, which implements domain
ports against SQLite, the filesystem, tree-sitter and git. Its submodules are
`fs_project_files_adapter`, `local_dependency_sources_adapter`, `tree_sitter_api_extractor_adapter`.
This keeps the behaviour of `adapters` explicit for every caller in the deps module.

Actors:
- `fs_project_files_adapter` - the fs project files adapter submodule
- `local_dependency_sources_adapter` - the local dependency sources adapter submodule
- `tree_sitter_api_extractor_adapter` - the tree sitter api extractor adapter submodule

Message Types:
- `fs_project_files_adapter` - the fs project files adapter submodule
- `local_dependency_sources_adapter` - the local dependency sources adapter submodule
- `tree_sitter_api_extractor_adapter` - the tree sitter api extractor adapter submodule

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

pub use adapters::fs_project_files_adapter::FsProjectFilesAdapter;
pub use adapters::local_dependency_sources_adapter::{
    DependencyHomes, LocalDependencySourcesAdapter,
};
pub use adapters::tree_sitter_api_extractor_adapter::TreeSitterApiExtractorAdapter;
