/*
Module Purpose: The `api_extractor_service` module holds `ApiExtractor`. It belongs to the deps
module, which resolves lockfile-exact dependency versions and serves their documentation from local
package caches without network access. It sits in the domain layer, which holds pure types and rules
and performs no I/O. It exports `ApiExtractor`. This keeps the behaviour of `api_extractor_service`
explicit for every caller in the deps module.

Contract Philosophy: `api_extractor_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`api_extractor_service` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access.

Key Contracts:
- `ApiExtractor` - the api extractor item
- `api_extractor_service` applies the same rule on every call, independent of call order

Implementation Location: `api_extractor_service` lives in
`sdk/crates/deps/domain/src/interfaces/services/mod.rs`, inside the deps domain crate. This keeps
the behaviour of `api_extractor_service` explicit for every caller in the deps module.

Usage Patterns: Call `api_extractor_service` from the deps services with already validated inputs
and use the result directly. This keeps the behaviour of `api_extractor_service` explicit for every
caller in the deps module. The deps module resolves lockfile-exact dependency versions and serves
their documentation from local package caches without network access.

Design Principles: `api_extractor_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`api_extractor_service` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access.

Related Modules: `ApiExtractor` - the api extractor item. This keeps the behaviour of
`api_extractor_service` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod api_extractor_service;

/*
Module Purpose: The `dependency_source_service` module holds `DependencySources`. It belongs to the
deps module, which resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access. It sits in the domain layer, which holds pure types and
rules and performs no I/O. It exports `DependencySources`. This keeps the behaviour of
`dependency_source_service` explicit for every caller in the deps module.

Contract Philosophy: `dependency_source_service` follows the workspace rules for layering, typed
errors and no inline literals, and depends only on the layers below its own. This keeps the
behaviour of `dependency_source_service` explicit for every caller in the deps module. The deps
module resolves lockfile-exact dependency versions and serves their documentation from local package
caches without network access.

Key Contracts:
- `DependencySources` - the dependency sources item
- `dependency_source_service` applies the same rule on every call, independent of call order

Implementation Location: `dependency_source_service` lives in
`sdk/crates/deps/domain/src/interfaces/services/mod.rs`, inside the deps domain crate. This keeps
the behaviour of `dependency_source_service` explicit for every caller in the deps module.

Usage Patterns: Call `dependency_source_service` from the deps services with already validated
inputs and use the result directly. This keeps the behaviour of `dependency_source_service` explicit
for every caller in the deps module. The deps module resolves lockfile-exact dependency versions and
serves their documentation from local package caches without network access.

Design Principles: `dependency_source_service` follows the workspace rules for layering, typed
errors and no inline literals, and depends only on the layers below its own. This keeps the
behaviour of `dependency_source_service` explicit for every caller in the deps module. The deps
module resolves lockfile-exact dependency versions and serves their documentation from local package
caches without network access.

Related Modules: `DependencySources` - the dependency sources item. This keeps the behaviour of
`dependency_source_service` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod dependency_source_service;

/*
Module Purpose: The `project_files_service` module holds `ProjectFiles`. It belongs to the deps
module, which resolves lockfile-exact dependency versions and serves their documentation from local
package caches without network access. It sits in the domain layer, which holds pure types and rules
and performs no I/O. It exports `ProjectFiles`. This keeps the behaviour of `project_files_service`
explicit for every caller in the deps module.

Contract Philosophy: `project_files_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`project_files_service` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access.

Key Contracts:
- `ProjectFiles` - the project files item
- `project_files_service` applies the same rule on every call, independent of call order

Implementation Location: `project_files_service` lives in
`sdk/crates/deps/domain/src/interfaces/services/mod.rs`, inside the deps domain crate. This keeps
the behaviour of `project_files_service` explicit for every caller in the deps module.

Usage Patterns: Call `project_files_service` from the deps services with already validated inputs
and use the result directly. This keeps the behaviour of `project_files_service` explicit for every
caller in the deps module. The deps module resolves lockfile-exact dependency versions and serves
their documentation from local package caches without network access.

Design Principles: `project_files_service` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own. This keeps the behaviour of
`project_files_service` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access.

Related Modules: `ProjectFiles` - the project files item. This keeps the behaviour of
`project_files_service` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod project_files_service;
