/*
Module Purpose: The `diff_service` module holds `DiffSource`. It belongs to the graph module, which
turns indexed definitions and references into a weighted symbol graph that powers the ranked repo
map and change impact reports. It sits in the domain layer, which holds pure types and rules and
performs no I/O. It exports `DiffSource`. This keeps the behaviour of `diff_service` explicit for
every caller in the graph module.

Contract Philosophy: `diff_service` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`diff_service` explicit for every caller in the graph module. The graph module turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

Key Contracts:
- `DiffSource` - the diff source item
- `diff_service` applies the same rule on every call, independent of call order

Implementation Location: `diff_service` lives in
`sdk/crates/graph/domain/src/interfaces/services/mod.rs`, inside the graph domain crate. This keeps
the behaviour of `diff_service` explicit for every caller in the graph module.

Usage Patterns: Call `diff_service` from the graph services with already validated inputs and use
the result directly. This keeps the behaviour of `diff_service` explicit for every caller in the
graph module. The graph module turns indexed definitions and references into a weighted symbol graph
that powers the ranked repo map and change impact reports.

Design Principles: `diff_service` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`diff_service` explicit for every caller in the graph module. The graph module turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

Related Modules: `DiffSource` - the diff source item. This keeps the behaviour of `diff_service`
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
pub mod diff_service;
