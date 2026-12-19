/*
Module Purpose: The `fold_region_service` module holds `FoldRegionSource`. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O. It exports `FoldRegionSource`. This keeps the behaviour of `fold_region_service` explicit for
every caller in the folder module.

Contract Philosophy: `fold_region_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`fold_region_service` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Key Contracts:
- `FoldRegionSource` - the fold region source item
- `fold_region_service` applies the same rule on every call, independent of call order

Implementation Location: `fold_region_service` lives in
`sdk/crates/folder/domain/src/interfaces/services/mod.rs`, inside the folder domain crate. This
keeps the behaviour of `fold_region_service` explicit for every caller in the folder module.

Usage Patterns: Call `fold_region_service` from the folder services with already validated inputs
and use the result directly. This keeps the behaviour of `fold_region_service` explicit for every
caller in the folder module. The folder module folds source files into token-budgeted outlines that
an agent can expand back to the exact original text.

Design Principles: `fold_region_service` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`fold_region_service` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Related Modules: `the` - a crate this file imports. `FoldRegionSource` - the fold region source
item. This keeps the behaviour of `fold_region_service` explicit for every caller in the folder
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
pub mod fold_region_service;

/*
Module Purpose: The `workspace_service` module holds `WorkspaceFiles`. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O. It exports `WorkspaceFiles`. This keeps the behaviour of `workspace_service` explicit for every
caller in the folder module.

Contract Philosophy: `workspace_service` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`workspace_service` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Key Contracts:
- `WorkspaceFiles` - the workspace files item
- `workspace_service` applies the same rule on every call, independent of call order

Implementation Location: `workspace_service` lives in
`sdk/crates/folder/domain/src/interfaces/services/mod.rs`, inside the folder domain crate. This
keeps the behaviour of `workspace_service` explicit for every caller in the folder module.

Usage Patterns: Call `workspace_service` from the folder services with already validated inputs and
use the result directly. This keeps the behaviour of `workspace_service` explicit for every caller
in the folder module. The folder module folds source files into token-budgeted outlines that an
agent can expand back to the exact original text.

Design Principles: `workspace_service` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`workspace_service` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Related Modules: `WorkspaceFiles` - the workspace files item. This keeps the behaviour of
`workspace_service` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod workspace_service;
