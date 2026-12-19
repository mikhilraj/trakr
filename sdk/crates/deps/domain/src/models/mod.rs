/*
Module Title: Deps Domain Aggregates

Module Description: The `aggregates` module declares `api_docs`, `lockfile`. It belongs to the deps
module, which resolves lockfile-exact dependency versions and serves their documentation from local
package caches without network access. It sits in the domain layer, which holds pure types and rules
and performs no I/O.

Domain Responsibility:
- `aggregates` gathers the aggregates items of the deps domain crate under one path
- `aggregates` keeps each aggregates item in its own file so every item has one home

Key Aggregates:
- `api_docs` - the api docs submodule
- `lockfile` - the lockfile submodule

Business Rules:
- items under `aggregates` depend only on the layers below the domain layer
- each file under `aggregates` holds one primary item named after the file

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
pub mod aggregates;

/*
Module Title: Deps Domain Value Objects

Module Description: The `value_objects` module declares `api_item`, `locked_package`,
`package_source`. It belongs to the deps module, which resolves lockfile-exact dependency versions
and serves their documentation from local package caches without network access. It sits in the
domain layer, which holds pure types and rules and performs no I/O.

Domain Responsibility:
- `value_objects` gathers the value objects items of the deps domain crate under one path
- `value_objects` keeps each value objects item in its own file so every item has one home

Key Aggregates:
- `api_item` - the api item submodule
- `locked_package` - the locked package submodule
- `package_source` - the package source submodule

Business Rules:
- items under `value_objects` depend only on the layers below the domain layer
- each file under `value_objects` holds one primary item named after the file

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
pub mod value_objects;
