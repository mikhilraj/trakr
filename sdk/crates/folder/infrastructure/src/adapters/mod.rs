/*
Purpose: The `ast_fold_region_adapter` module holds `AstFoldRegionAdapter`, `new`. It belongs to the
folder module, which folds source files into token-budgeted outlines that an agent can expand back
to the exact original text. It sits in the infrastructure layer, which implements domain ports
against SQLite, the filesystem, tree-sitter and git. It exports `AstFoldRegionAdapter`, `new`. This
keeps the behaviour of `ast_fold_region_adapter` explicit for every caller in the folder module.

External Service: `ast_fold_region_adapter` has the external service expected of the folder
infrastructure layer and adds no special behaviour of its own.

Implements:
- `AstFoldRegionAdapter` - the ast fold region adapter item
- `new` - the new item

Integration Approach: `ast_fold_region_adapter` has the integration approach expected of the folder
infrastructure layer and adds no special behaviour of its own.

Contents:
- `AstFoldRegionAdapter` - the ast fold region adapter item
- `new` - the new item

Performance Considerations: `ast_fold_region_adapter` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `ast_fold_region_adapter` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Serialization Strategy: `ast_fold_region_adapter` maps between the in-memory domain values and their
stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `ast_fold_region_adapter` works on local workspace data only, sends
nothing over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `AstFoldRegionAdapter` - the ast fold region adapter item
- `new` - the new item

Related Modules:
- `AstFoldRegionAdapter` - the ast fold region adapter item
- `new` - the new item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod ast_fold_region_adapter;

/*
Purpose: The `fs_workspace_adapter` module holds `FsWorkspaceAdapter`, `new`. It belongs to the
folder module, which folds source files into token-budgeted outlines that an agent can expand back
to the exact original text. It sits in the infrastructure layer, which implements domain ports
against SQLite, the filesystem, tree-sitter and git. It exports `FsWorkspaceAdapter`, `new`. This
keeps the behaviour of `fs_workspace_adapter` explicit for every caller in the folder module.

External Service: `fs_workspace_adapter` has the external service expected of the folder
infrastructure layer and adds no special behaviour of its own.

Implements:
- `FsWorkspaceAdapter` - the fs workspace adapter item
- `new` - the new item

Integration Approach: `fs_workspace_adapter` has the integration approach expected of the folder
infrastructure layer and adds no special behaviour of its own.

Contents:
- `FsWorkspaceAdapter` - the fs workspace adapter item
- `new` - the new item

Performance Considerations: `fs_workspace_adapter` runs in constant time apart from the allocation
of the value it returns.

Error Handling: `fs_workspace_adapter` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Serialization Strategy: `fs_workspace_adapter` maps between the in-memory domain values and their
stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `fs_workspace_adapter` works on local workspace data only, sends nothing
over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `FsWorkspaceAdapter` - the fs workspace adapter item
- `new` - the new item

Related Modules:
- `FsWorkspaceAdapter` - the fs workspace adapter item
- `new` - the new item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod fs_workspace_adapter;
