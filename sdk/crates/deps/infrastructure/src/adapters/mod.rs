/*
Purpose: The `fs_project_files_adapter` module holds `FsProjectFilesAdapter`, `new`. It belongs to
the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git. It exports
`FsProjectFilesAdapter`, `new`. This keeps the behaviour of `fs_project_files_adapter` explicit for
every caller in the deps module.

External Service: `fs_project_files_adapter` has the external service expected of the deps
infrastructure layer and adds no special behaviour of its own.

Implements:
- `FsProjectFilesAdapter` - the fs project files adapter item
- `new` - the new item

Integration Approach: `fs_project_files_adapter` has the integration approach expected of the deps
infrastructure layer and adds no special behaviour of its own.

Contents:
- `FsProjectFilesAdapter` - the fs project files adapter item
- `new` - the new item

Performance Considerations: `fs_project_files_adapter` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `fs_project_files_adapter` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Serialization Strategy: `fs_project_files_adapter` maps between the in-memory domain values and
their stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `fs_project_files_adapter` works on local workspace data only, sends
nothing over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `it` - a crate this file imports
- `FsProjectFilesAdapter` - the fs project files adapter item
- `new` - the new item

Related Modules:
- `it` - a crate this file imports
- `FsProjectFilesAdapter` - the fs project files adapter item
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
pub mod fs_project_files_adapter;

/*
Purpose: Finds the exact locked version of a package in local caches only -  - Cargo - `<cargo
home>/registry/src/ * /<name>-<version>/` or `vendor/` - npm - the lockfile's `node_modules/...`
location (`.d.ts` typings first), `@types/` fallback - PyPI - `<venv>/lib/python* /site-packages/`
via the `<name>-<version>.dist-info` record - Gradle - unpacked sources under the sources dir or
`<gradle home>/caches/modules-2/files-2.1/` - SwiftPM - `.build/checkouts/<identity>/`. It belongs
to the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access.

External Service: `local_dependency_sources_adapter` has the external service expected of the deps
infrastructure layer and adds no special behaviour of its own.

Implements:
- `DependencyHomes` - the dependency homes item
- `from_env` - the from env item
- `LocalDependencySourcesAdapter` - the local dependency sources adapter item
- `new` - the new item

Integration Approach: `local_dependency_sources_adapter` has the integration approach expected of
the deps infrastructure layer and adds no special behaviour of its own.

Contents:
- `DependencyHomes` - the dependency homes item
- `from_env` - the from env item
- `LocalDependencySourcesAdapter` - the local dependency sources adapter item
- `new` - the new item

Performance Considerations: `local_dependency_sources_adapter` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `local_dependency_sources_adapter` itself has no failure mode; the operations that
use it return `Result` values with the engine error codes.

Serialization Strategy: `local_dependency_sources_adapter` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `local_dependency_sources_adapter` works on local workspace data only,
sends nothing over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `it` - a crate this file imports
- `DependencyHomes` - the dependency homes item
- `from_env` - the from env item
- `LocalDependencySourcesAdapter` - the local dependency sources adapter item
- `new` - the new item

Related Modules:
- `it` - a crate this file imports
- `DependencyHomes` - the dependency homes item
- `from_env` - the from env item
- `LocalDependencySourcesAdapter` - the local dependency sources adapter item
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
pub mod local_dependency_sources_adapter;

/*
Purpose: The `tree_sitter_api_extractor_adapter` module holds `TreeSitterApiExtractorAdapter`,
`new`. It belongs to the deps module, which resolves lockfile-exact dependency versions and serves
their documentation from local package caches without network access. It sits in the infrastructure
layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git. It exports
`TreeSitterApiExtractorAdapter`, `new`. This keeps the behaviour of
`tree_sitter_api_extractor_adapter` explicit for every caller in the deps module.

External Service: `tree_sitter_api_extractor_adapter` has the external service expected of the deps
infrastructure layer and adds no special behaviour of its own.

Implements:
- `TreeSitterApiExtractorAdapter` - the tree sitter api extractor adapter item
- `new` - the new item

Integration Approach: `tree_sitter_api_extractor_adapter` has the integration approach expected of
the deps infrastructure layer and adds no special behaviour of its own.

Contents:
- `TreeSitterApiExtractorAdapter` - the tree sitter api extractor adapter item
- `new` - the new item

Performance Considerations: `tree_sitter_api_extractor_adapter` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `tree_sitter_api_extractor_adapter` itself has no failure mode; the operations that
use it return `Result` values with the engine error codes.

Serialization Strategy: `tree_sitter_api_extractor_adapter` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip.

Authentication & Security: `tree_sitter_api_extractor_adapter` works on local workspace data only,
sends nothing over the network and stores no secrets.

Thread Safety: The module declares items only and owns no global state, so importing it from several
threads is safe; each item states its own sharing rules.

Dependencies:
- `TreeSitterApiExtractorAdapter` - the tree sitter api extractor adapter item
- `new` - the new item

Related Modules:
- `TreeSitterApiExtractorAdapter` - the tree sitter api extractor adapter item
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
pub mod tree_sitter_api_extractor_adapter;
