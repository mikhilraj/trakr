/*
Module Purpose: The `graph_repository` module holds `GraphRepository`. It belongs to the graph
module, which turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports. It sits in the domain layer, which holds pure types and
rules and performs no I/O. It exports `GraphRepository`. This keeps the behaviour of
`graph_repository` explicit for every caller in the graph module.

Contract Philosophy: `graph_repository` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`graph_repository` explicit for every caller in the graph module. The graph module turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

Key Contracts:
- `GraphRepository` - the graph repository item
- `graph_repository` applies the same rule on every call, independent of call order

Implementation Location: `graph_repository` lives in
`sdk/crates/graph/domain/src/interfaces/repositories/mod.rs`, inside the graph domain crate. This
keeps the behaviour of `graph_repository` explicit for every caller in the graph module.

Usage Patterns: Call `graph_repository` from the graph services with already validated inputs and
use the result directly. This keeps the behaviour of `graph_repository` explicit for every caller in
the graph module. The graph module turns indexed definitions and references into a weighted symbol
graph that powers the ranked repo map and change impact reports.

Design Principles: `graph_repository` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`graph_repository` explicit for every caller in the graph module. The graph module turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

Related Modules: `GraphRepository` - the graph repository item. This keeps the behaviour of
`graph_repository` explicit for every caller in the graph module. The graph module turns indexed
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
pub mod graph_repository;
