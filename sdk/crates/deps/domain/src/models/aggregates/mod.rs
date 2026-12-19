/*
Module Title: Deps Domain Api Docs

Module Description: Ranking and byte-budgeted rendering of a dependency's public API. It belongs to
the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the domain layer, which holds pure
types and rules and performs no I/O.

Domain Responsibility:
- `api_docs` gathers the api docs items of the deps domain crate under one path
- `api_docs` keeps each api docs item in its own file so every item has one home

Key Aggregates:
- `ApiDocs` - the api docs item
- `render_api_docs` - the render api docs item

Business Rules:
- items under `api_docs` depend only on the layers below the domain layer
- each file under `api_docs` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Deps context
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
pub mod api_docs;

/*
Module Title: Deps Domain Lockfile

Module Description: Lockfile parsers for Cargo, npm, pnpm, uv, Poetry, pip, Gradle (lockfile and
version catalog) and SwiftPM. Each reads only the subset of its format that pins name + version. It
belongs to the deps module, which resolves lockfile-exact dependency versions and serves their
documentation from local package caches without network access.

Domain Responsibility:
- `lockfile` gathers the lockfile items of the deps domain crate under one path
- `lockfile` keeps each lockfile item in its own file so every item has one home

Key Aggregates:
- `LockfileKind` - the lockfile kind item
- `ALL` - the all item
- `path` - the path item
- `alternate_paths` - the alternate paths item
- `ecosystem` - the ecosystem item
- `parse_lockfile` - the parse lockfile item

Business Rules:
- items under `lockfile` depend only on the layers below the domain layer
- each file under `lockfile` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Deps context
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
pub mod lockfile;
