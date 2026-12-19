/*
Module Purpose: The `services` module declares `api_extractor_service`, `dependency_source_service`,
`project_files_service`. It belongs to the deps module, which resolves lockfile-exact dependency
versions and serves their documentation from local package caches without network access. It sits in
the domain layer, which holds pure types and rules and performs no I/O. Its submodules are
`api_extractor_service`, `dependency_source_service`, `project_files_service`. This keeps the
behaviour of `services` explicit for every caller in the deps module.

Contract Philosophy: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the deps module. The deps module resolves lockfile-exact dependency
versions and serves their documentation from local package caches without network access.

Key Contracts:
- `api_extractor_service` - the api extractor service submodule
- `dependency_source_service` - the dependency source service submodule
- `project_files_service` - the project files service submodule

Implementation Location: `services` lives in `sdk/crates/deps/domain/src/interfaces/mod.rs`, inside
the deps domain crate. This keeps the behaviour of `services` explicit for every caller in the deps
module.

Usage Patterns: Call `services` from the deps services with already validated inputs and use the
result directly. This keeps the behaviour of `services` explicit for every caller in the deps
module. The deps module resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access.

Design Principles: `services` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own. This keeps the behaviour of `services`
explicit for every caller in the deps module. The deps module resolves lockfile-exact dependency
versions and serves their documentation from local package caches without network access.

Related Modules: `api_extractor_service` - the api extractor service submodule.
`dependency_source_service` - the dependency source service submodule. `project_files_service` - the
project files service submodule. This keeps the behaviour of `services` explicit for every caller in
the deps module.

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
