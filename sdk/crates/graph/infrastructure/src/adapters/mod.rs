/*
Purpose: Runs the local `git` binary to list changed files and hunks. Arguments are passed as a
vector (no shell) and revision ranges are validated by `DiffSpec::parse`. It belongs to the graph
module, which turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports. It sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git.

External Service: `git_diff_adapter` has the external service expected of the graph infrastructure
layer and adds no special behaviour of its own.

Implements:
- `GitDiffAdapter` - the git diff adapter item
- `new` - the new item

Integration Approach: `git_diff_adapter` has the integration approach expected of the graph
infrastructure layer and adds no special behaviour of its own.

Contents:
- `GitDiffAdapter` - the git diff adapter item
- `new` - the new item

Performance Considerations: `git_diff_adapter` runs in constant time apart from the allocation of
the value it returns.

Error Handling: `git_diff_adapter` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Serialization Strategy: `git_diff_adapter` maps between the in-memory domain values and their stored
or wire form field by field, without losing information on a round trip.

Authentication & Security: `git_diff_adapter` works on local workspace data only, sends nothing over
the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `GitDiffAdapter` - the git diff adapter item
- `new` - the new item

Related Modules:
- `GitDiffAdapter` - the git diff adapter item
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
pub mod git_diff_adapter;
