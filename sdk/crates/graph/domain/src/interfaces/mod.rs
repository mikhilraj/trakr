/*
Module Purpose: The `repositories` module declares `graph_repository`. It belongs to the graph
module, which turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports. It sits in the domain layer, which holds pure types and
rules and performs no I/O. Its submodules are `graph_repository`.

Contract Philosophy: `repositories` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`repositories` explicit for every caller in the graph module. The graph module turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

Key Contracts:
- `graph_repository` - the graph repository submodule
- `repositories` applies the same rule on every call, independent of call order

Implementation Location: `repositories` lives in `sdk/crates/graph/domain/src/interfaces/mod.rs`,
inside the graph domain crate. This keeps the behaviour of `repositories` explicit for every caller
in the graph module.

Usage Patterns: Call `repositories` from the graph services with already validated inputs and use
the result directly. This keeps the behaviour of `repositories` explicit for every caller in the
graph module. The graph module turns indexed definitions and references into a weighted symbol graph
that powers the ranked repo map and change impact reports.

Design Principles: `repositories` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`repositories` explicit for every caller in the graph module. The graph module turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

Related Modules: `graph_repository` - the graph repository submodule. This keeps the behaviour of
`repositories` explicit for every caller in the graph module. The graph module turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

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
Module Purpose: The `services` module declares `diff_service`. It belongs to the graph module, which
turns indexed definitions and references into a weighted symbol graph that powers the ranked repo
map and change impact reports. It sits in the domain layer, which holds pure types and rules and
performs no I/O. Its submodules are `diff_service`.

Contract Philosophy: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the graph module. The graph module turns indexed definitions and
references into a weighted symbol graph that powers the ranked repo map and change impact reports.

Key Contracts:
- `diff_service` - the diff service submodule
- `services` applies the same rule on every call, independent of call order

Implementation Location: `services` lives in `sdk/crates/graph/domain/src/interfaces/mod.rs`, inside
the graph domain crate. This keeps the behaviour of `services` explicit for every caller in the
graph module.

Usage Patterns: Call `services` from the graph services with already validated inputs and use the
result directly. This keeps the behaviour of `services` explicit for every caller in the graph
module. The graph module turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Design Principles: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the graph module. The graph module turns indexed definitions and
references into a weighted symbol graph that powers the ranked repo map and change impact reports.

Related Modules: `diff_service` - the diff service submodule. This keeps the behaviour of `services`
explicit for every caller in the graph module. The graph module turns indexed definitions and
references into a weighted symbol graph that powers the ranked repo map and change impact reports.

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
