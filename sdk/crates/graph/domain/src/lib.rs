//! Graph domain: the symbol graph aggregate (reference resolution, Personalized PageRank,
//! reverse-call reach), diff specifications and unified-diff parsing. Pure standard library.

/*
Module Title: Graph Domain Interfaces

Module Description: The `interfaces` module declares `repositories`, `services`. It belongs to the
graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Domain Responsibility:
- `interfaces` gathers the interfaces items of the graph domain crate under one path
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
Bounded Context: Graph context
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
Module Title: Graph Domain Models

Module Description: The `models` module declares `aggregates`, `value_objects`. It belongs to the
graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Domain Responsibility:
- `models` gathers the models items of the graph domain crate under one path
- `models` keeps each models item in its own file so every item has one home

Key Constants:
- `aggregates` - the aggregates submodule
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
Bounded Context: Graph context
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

pub use interfaces::repositories::graph_repository::GraphRepository;
pub use interfaces::services::diff_service::DiffSource;
pub use models::aggregates::symbol_graph::{GraphNode, RawReference, SymbolGraph};
pub use models::value_objects::diff_spec::DiffSpec;
pub use models::value_objects::file_change::FileChange;
