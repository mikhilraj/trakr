/*
Module Purpose: The `file_extract` module holds `FileExtract`, `calls_from`. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index.

Value Object Pattern: `file_extract` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal. This
keeps the behaviour of `file_extract` explicit for every caller in the indexer module.

Contains:
- `FileExtract` - the file extract item
- `calls_from` - the calls from item

Immutability Contract: `file_extract` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `file_extract` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `file_extract` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `file_extract` from the indexer services with already validated inputs and use
the result directly.

Domain Context: `file_extract` gathers the file extract items of the indexer domain crate under one
path. `file_extract` keeps each file extract item in its own file so every item has one home.

Related Modules:
- `FileExtract` - the file extract item
- `calls_from` - the calls from item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod file_extract;

/*
Module Purpose: The `index_stats` module holds `IndexStats`. It belongs to the indexer module, which
walks the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Value Object Pattern: `index_stats` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `index_stats` explicit for every caller in the indexer module.

Contains:
- `IndexStats` - the index stats item
- `index_stats` applies the same rule on every call, independent of call order

Immutability Contract: `index_stats` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `index_stats` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `index_stats` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `index_stats` from the indexer services with already validated inputs and use
the result directly.

Domain Context: `index_stats` gathers the index stats items of the indexer domain crate under one
path. `index_stats` keeps each index stats item in its own file so every item has one home.

Related Modules:
- `IndexStats` - the index stats item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod index_stats;

/*
Module Purpose: The `reference` module holds `Reference`. It belongs to the indexer module, which
walks the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Value Object Pattern: `reference` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `reference` explicit for every caller in the indexer module.

Contains:
- `Reference` - the reference item
- `reference` applies the same rule on every call, independent of call order

Immutability Contract: `reference` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `reference` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `reference` performs no runtime validation of its own; the types of its inputs
already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `reference` from the indexer services with already validated inputs and use the
result directly.

Domain Context: `reference` gathers the reference items of the indexer domain crate under one path.
`reference` keeps each reference item in its own file so every item has one home.

Related Modules:
- `Reference` - the reference item
- `reference` applies the same rule on every call, independent of call order

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod reference;

/*
Module Purpose: The `search_hit` module holds `SearchHit`. It belongs to the indexer module, which
walks the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Value Object Pattern: `search_hit` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `search_hit` explicit for every caller in the indexer module.

Contains:
- `SearchHit` - the search hit item
- `search_hit` applies the same rule on every call, independent of call order

Immutability Contract: `search_hit` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `search_hit` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `search_hit` performs no runtime validation of its own; the types of its inputs
already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `search_hit` from the indexer services with already validated inputs and use
the result directly.

Domain Context: `search_hit` gathers the search hit items of the indexer domain crate under one
path. `search_hit` keeps each search hit item in its own file so every item has one home.

Related Modules:
- `SearchHit` - the search hit item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod search_hit;

/*
Module Purpose: The `walked_file` module holds `WalkedFile`. It belongs to the indexer module, which
walks the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Value Object Pattern: `walked_file` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `walked_file` explicit for every caller in the indexer module.

Contains:
- `WalkedFile` - the walked file item
- `walked_file` applies the same rule on every call, independent of call order

Immutability Contract: `walked_file` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `walked_file` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `walked_file` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `walked_file` from the indexer services with already validated inputs and use
the result directly.

Domain Context: `walked_file` gathers the walked file items of the indexer domain crate under one
path. `walked_file` keeps each walked file item in its own file so every item has one home.

Related Modules:
- `WalkedFile` - the walked file item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod walked_file;
