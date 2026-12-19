/*
Module Title: Indexer Domain File Is Indexable Specification

Module Description: The `file_is_indexable_specification` module holds `FileIsIndexable`,
`language_of`. It belongs to the indexer module, which walks the workspace, parses supported source
files with tree-sitter and records their symbols and references in the local index.

Domain Responsibility:
- `file_is_indexable_specification` gathers the file is indexable specification items of the indexer
  domain crate under one path
- `file_is_indexable_specification` keeps each file is indexable specification item in its own file
  so every item has one home

Key Specifications:
- `FileIsIndexable` - the file is indexable item
- `language_of` - the language of item

Business Rules:
- items under `file_is_indexable_specification` depend only on the layers below the domain layer
- each file under `file_is_indexable_specification` holds one primary item named after the file

Composability:
- `file_is_indexable_specification` gathers the file is indexable specification items of the indexer
  domain crate under one path
- `file_is_indexable_specification` keeps each file is indexable specification item in its own file
  so every item has one home

Architecture Layer: Domain layer
Bounded Context: Indexer context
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
pub mod file_is_indexable_specification;

/*
Module Title: Indexer Domain Ignore Rules Specification

Module Description: Gitignore semantics for the source walk - `*`, `?`, `(...)`, `**`, leading `/`
anchors, trailing `/` directory-only patterns and `!` negation, with the last match winning. Nested
`.gitignore` files apply below their own directory.

Domain Responsibility:
- `ignore_rules_specification` gathers the ignore rules specification items of the indexer domain
  crate under one path
- `ignore_rules_specification` keeps each ignore rules specification item in its own file so every
  item has one home

Key Specifications:
- `IgnoreRules` - the ignore rules item
- `new` - the new item
- `add_gitignore` - the add gitignore item
- `is_ignored` - the is ignored item

Business Rules:
- items under `ignore_rules_specification` depend only on the layers below the domain layer
- each file under `ignore_rules_specification` holds one primary item named after the file

Composability:
- `ignore_rules_specification` gathers the ignore rules specification items of the indexer domain
  crate under one path
- `ignore_rules_specification` keeps each ignore rules specification item in its own file so every
  item has one home

Architecture Layer: Domain layer
Bounded Context: Indexer context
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
pub mod ignore_rules_specification;
