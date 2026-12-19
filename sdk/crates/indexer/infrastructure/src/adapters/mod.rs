/*
Purpose: Walks the repository from disk, honoring nested `.gitignore` files and `.git/info/exclude`,
never following symbolic links. It belongs to the indexer module, which walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.
It sits in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
tree-sitter and git. It exports `FsSourceTreeAdapter`, `new`, `resolve`.

External Service: `fs_source_tree_adapter` has the external service expected of the indexer
infrastructure layer and adds no special behaviour of its own.

Implements:
- `FsSourceTreeAdapter` - the fs source tree adapter item
- `new` - the new item
- `resolve` - the resolve item

Integration Approach: `fs_source_tree_adapter` has the integration approach expected of the indexer
infrastructure layer and adds no special behaviour of its own.

Contents:
- `FsSourceTreeAdapter` - the fs source tree adapter item
- `new` - the new item
- `resolve` - the resolve item

Performance Considerations: `fs_source_tree_adapter` runs in constant time apart from the allocation
of the value it returns.

Error Handling: `fs_source_tree_adapter` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Serialization Strategy: `fs_source_tree_adapter` maps between the in-memory domain values and their
stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `fs_source_tree_adapter` works on local workspace data only, sends
nothing over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `FsSourceTreeAdapter` - the fs source tree adapter item
- `new` - the new item
- `resolve` - the resolve item

Related Modules:
- `FsSourceTreeAdapter` - the fs source tree adapter item
- `new` - the new item
- `resolve` - the resolve item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod fs_source_tree_adapter;

/*
Purpose: Tree-sitter extraction of definitions, calls, imports, tests and doc comments for Rust,
TypeScript (.ts/.tsx), Python (.py/.pyi), Kotlin (.kt/.kts) and Swift. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git.

External Service: `tree_sitter_parser_adapter` has the external service expected of the indexer
infrastructure layer and adds no special behaviour of its own.

Implements:
- `TreeSitterParserAdapter` - the tree sitter parser adapter item
- `new` - the new item
- `grammar` - the grammar item
- `is_test_path` - the is test path item

Integration Approach: `tree_sitter_parser_adapter` has the integration approach expected of the
indexer infrastructure layer and adds no special behaviour of its own.

Contents:
- `TreeSitterParserAdapter` - the tree sitter parser adapter item
- `new` - the new item
- `grammar` - the grammar item
- `is_test_path` - the is test path item

Performance Considerations: `tree_sitter_parser_adapter` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `tree_sitter_parser_adapter` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Serialization Strategy: `tree_sitter_parser_adapter` maps between the in-memory domain values and
their stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `tree_sitter_parser_adapter` works on local workspace data only, sends
nothing over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `TreeSitterParserAdapter` - the tree sitter parser adapter item
- `new` - the new item
- `grammar` - the grammar item
- `is_test_path` - the is test path item

Related Modules:
- `TreeSitterParserAdapter` - the tree sitter parser adapter item
- `new` - the new item
- `grammar` - the grammar item
- `is_test_path` - the is test path item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod tree_sitter_parser_adapter;
