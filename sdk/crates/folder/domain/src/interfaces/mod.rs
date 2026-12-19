/*
Module Purpose: The `repositories` module declares `fold_repository`. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O. Its submodules are `fold_repository`. This keeps the behaviour of `repositories` explicit for
every caller in the folder module.

Contract Philosophy: `repositories` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`repositories` explicit for every caller in the folder module. The folder module folds source files
into token-budgeted outlines that an agent can expand back to the exact original text.

Key Contracts:
- `fold_repository` - the fold repository submodule
- `repositories` applies the same rule on every call, independent of call order

Implementation Location: `repositories` lives in `sdk/crates/folder/domain/src/interfaces/mod.rs`,
inside the folder domain crate. This keeps the behaviour of `repositories` explicit for every caller
in the folder module.

Usage Patterns: Call `repositories` from the folder services with already validated inputs and use
the result directly. This keeps the behaviour of `repositories` explicit for every caller in the
folder module. The folder module folds source files into token-budgeted outlines that an agent can
expand back to the exact original text.

Design Principles: `repositories` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`repositories` explicit for every caller in the folder module. The folder module folds source files
into token-budgeted outlines that an agent can expand back to the exact original text.

Related Modules: `fold_repository` - the fold repository submodule. This keeps the behaviour of
`repositories` explicit for every caller in the folder module. The folder module folds source files
into token-budgeted outlines that an agent can expand back to the exact original text.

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

/*
Module Purpose: The `services` module declares `fold_region_service`, `workspace_service`. It
belongs to the folder module, which folds source files into token-budgeted outlines that an agent
can expand back to the exact original text. It sits in the domain layer, which holds pure types and
rules and performs no I/O. Its submodules are `fold_region_service`, `workspace_service`. This keeps
the behaviour of `services` explicit for every caller in the folder module.

Contract Philosophy: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the folder module. The folder module folds source files into
token-budgeted outlines that an agent can expand back to the exact original text.

Key Contracts:
- `fold_region_service` - the fold region service submodule
- `workspace_service` - the workspace service submodule

Implementation Location: `services` lives in `sdk/crates/folder/domain/src/interfaces/mod.rs`,
inside the folder domain crate. This keeps the behaviour of `services` explicit for every caller in
the folder module.

Usage Patterns: Call `services` from the folder services with already validated inputs and use the
result directly. This keeps the behaviour of `services` explicit for every caller in the folder
module. The folder module folds source files into token-budgeted outlines that an agent can expand
back to the exact original text.

Design Principles: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the folder module. The folder module folds source files into
token-budgeted outlines that an agent can expand back to the exact original text.

Related Modules: `fold_region_service` - the fold region service submodule. `workspace_service` -
the workspace service submodule. This keeps the behaviour of `services` explicit for every caller in
the folder module.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod services;
