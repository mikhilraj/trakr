//! Folder domain: fold regions, fold records, the byte-budgeted fold planner and byte-exact
//! splice / unsplice of fold stubs. Pure standard library.

/*
Module Title: Folder Domain Interfaces

Module Description: The `interfaces` module declares `repositories`, `services`. It belongs to the
folder module, which folds source files into token-budgeted outlines that an agent can expand back
to the exact original text.

Domain Responsibility:
- `interfaces` gathers the interfaces items of the folder domain crate under one path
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
Bounded Context: Folder context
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
Module Title: Folder Domain Models

Module Description: The `models` module declares `aggregates`, `entities`, `value_objects`. It
belongs to the folder module, which folds source files into token-budgeted outlines that an agent
can expand back to the exact original text.

Domain Responsibility:
- `models` gathers the models items of the folder domain crate under one path
- `models` keeps each models item in its own file so every item has one home

Key Constants:
- `aggregates` - the aggregates submodule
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
Bounded Context: Folder context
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

pub use interfaces::repositories::fold_repository::FoldRepository;
pub use interfaces::services::fold_region_service::FoldRegionSource;
pub use interfaces::services::workspace_service::WorkspaceFiles;
pub use models::aggregates::fold_plan::{FoldOutcome, FoldPlan, find_stub_ids, unsplice};
pub use models::entities::fold_record::FoldRecord;
pub use models::value_objects::fold_region::FoldRegion;
