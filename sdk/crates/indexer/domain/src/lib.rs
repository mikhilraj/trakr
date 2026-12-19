//! Indexer domain: source files, extracted symbols and references, ignore rules and the ports
//! the indexing service drives. Pure standard library.

/*
Module Title: Indexer Domain Interfaces

Module Description: The `interfaces` module declares `repositories`, `services`. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Domain Responsibility:
- `interfaces` gathers the interfaces items of the indexer domain crate under one path
- `interfaces` keeps each interfaces item in its own file so every item has one home

Key Constants:
- `repositories` - the repositories submodule
- `services` - the services submodule

Cross-Cutting Usage:
- import items through the `interfaces` path from the application crates rather than reaching into
  private files
- add a new interfaces item as its own file under this module and declare it in its `mod.rs`

Business Rules:
- items under `interfaces` depend only on the layers below the domain layer
- each file under `interfaces` holds one primary item named after the file

Usage Guidelines: Import items through the `interfaces` path from the application crates rather than
reaching into private files. Add a new interfaces item as its own file under this module and declare
it in its `mod.rs`.

Architecture Layer: Domain layer
Bounded Context: Indexer context
Team: Engine maintainers

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod interfaces;

/*
Module Title: Indexer Domain Models

Module Description: The `models` module declares `entities`, `value_objects`. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Domain Responsibility:
- `models` gathers the models items of the indexer domain crate under one path
- `models` keeps each models item in its own file so every item has one home

Key Constants:
- `entities` - the entities submodule
- `value_objects` - the value objects submodule

Cross-Cutting Usage:
- import items through the `models` path from the application crates rather than reaching into
  private files
- add a new models item as its own file under this module and declare it in its `mod.rs`

Business Rules:
- items under `models` depend only on the layers below the domain layer
- each file under `models` holds one primary item named after the file

Usage Guidelines: Import items through the `models` path from the application crates rather than
reaching into private files. Add a new models item as its own file under this module and declare it
in its `mod.rs`.

Architecture Layer: Domain layer
Bounded Context: Indexer context
Team: Engine maintainers

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod models;

/*
Module Title: Indexer Domain Specifications

Module Description: The `specifications` module declares `file_is_indexable_specification`,
`ignore_rules_specification`. It belongs to the indexer module, which walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.

Domain Responsibility:
- `specifications` gathers the specifications items of the indexer domain crate under one path
- `specifications` keeps each specifications item in its own file so every item has one home

Key Constants:
- `file_is_indexable_specification` - the file is indexable specification submodule
- `ignore_rules_specification` - the ignore rules specification submodule

Cross-Cutting Usage:
- import items through the `specifications` path from the application crates rather than reaching
  into private files
- add a new specifications item as its own file under this module and declare it in its `mod.rs`

Business Rules:
- items under `specifications` depend only on the layers below the domain layer
- each file under `specifications` holds one primary item named after the file

Usage Guidelines: Import items through the `specifications` path from the application crates rather
than reaching into private files. Add a new specifications item as its own file under this module
and declare it in its `mod.rs`.

Architecture Layer: Domain layer
Bounded Context: Indexer context
Team: Engine maintainers

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod specifications;

pub use interfaces::repositories::index_repository::{IndexChange, IndexRepository};
pub use interfaces::services::source_parser_service::SourceParser;
pub use interfaces::services::source_tree_service::SourceTree;
pub use models::entities::source_file::SourceFile;
pub use models::entities::symbol::Symbol;
pub use models::value_objects::file_extract::FileExtract;
pub use models::value_objects::index_stats::IndexStats;
pub use models::value_objects::reference::Reference;
pub use models::value_objects::search_hit::SearchHit;
pub use models::value_objects::walked_file::WalkedFile;
pub use specifications::file_is_indexable_specification::FileIsIndexable;
pub use specifications::ignore_rules_specification::IgnoreRules;
