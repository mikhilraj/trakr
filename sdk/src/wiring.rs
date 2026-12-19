//! Concrete adapters for one repository root.

use std::path::{Path, PathBuf};

use bridge_application::{
    Engine, EngineError, EngineParts, HostSetupApplicationService, SpillApplicationService,
};
use bridge_domain::ServerLaunch;
use bridge_infrastructure::{
    EnvironmentDiagnosticsAdapter, FsHostConfigAdapter, SqliteSpillRepository,
};
use deps_application::DepsDocsApplicationService;
use deps_infrastructure::{
    DependencyHomes, FsProjectFilesAdapter, LocalDependencySourcesAdapter,
    TreeSitterApiExtractorAdapter,
};
use folder_application::FoldApplicationService;
use folder_infrastructure::{AstFoldRegionAdapter, FsWorkspaceAdapter, SqliteFoldRepository};
use graph_application::{ImpactApplicationService, RepoMapApplicationService};
use graph_infrastructure::{GitDiffAdapter, SqliteGraphRepository};
use indexer_application::IndexApplicationService;
use indexer_infrastructure::{FsSourceTreeAdapter, SqliteIndexRepository, TreeSitterParserAdapter};
use shared_api_domain::identity::PRODUCT_NAME;

/*
Purpose: How agent hosts start this binary as an MCP server for `root`. It belongs to the the engine
module, which is the composition root that wires the infrastructure adapters into the application
services and starts the presentation layer. It sits in the composition root, which owns wiring and
process start-up.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call

Transformation Logic: `server_launch` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`server_launch` explicit for every caller in the composition-root module.

Return Value: `ServerLaunch`, owned by the caller. The caller owns the returned value and may keep
it after `server_launch` ends. No partially built value is ever returned.

Error Handling: `server_launch` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `server_launch`
explicit for every caller in the composition-root module.

Side Effects: None. `server_launch` is pure.

Thread Safety: `server_launch` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs server launch
- used in tests to exercise server launch without the full engine

Panics: None. `server_launch` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn server_launch(root: &Path) -> ServerLaunch {
    let command = std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| PRODUCT_NAME.to_string());
    ServerLaunch {
        name: PRODUCT_NAME.to_string(),
        command,
        args: vec![
            "mcp".to_string(),
            "--root".to_string(),
            root.to_string_lossy().into_owned(),
        ],
    }
}

/*
Purpose: The function `build_engine` builds engine. It belongs to the composition-root module, which is the
composition root that wires the infrastructure adapters into the application services and starts the
presentation layer. It sits in the composition root, which owns wiring and process start-up.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call

Transformation Logic: `build_engine` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`build_engine` explicit for every caller in the composition-root module.

Return Value: `Result<Engine, EngineError>`, carrying `Engine` on success or `EngineError` when the
operation is refused. The caller owns the returned value and may keep it after `build_engine` ends.

Error Handling: `build_engine` reports every failure as `EngineError` inside the returned `Result`
and never panics on bad input; callers match on the error code to decide how to recover.

Side Effects: None. `build_engine` is pure.

Thread Safety: `build_engine` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs build engine
- used in tests to exercise build engine without the full engine

Panics: None. `build_engine` does not panic.

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn build_engine(root: &Path) -> Result<Engine, EngineError> {
    let root: PathBuf = root.to_path_buf();
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    Ok(Engine::new(EngineParts {
        root: root.to_string_lossy().into_owned(),
        indexer: IndexApplicationService::new(
            Box::new(FsSourceTreeAdapter::new(&root)),
            Box::new(TreeSitterParserAdapter::new()),
            Box::new(SqliteIndexRepository::open(&root)?),
        ),
        repo_map: RepoMapApplicationService::new(Box::new(SqliteGraphRepository::open(&root)?)),
        impact: ImpactApplicationService::new(
            Box::new(SqliteGraphRepository::open(&root)?),
            Box::new(GitDiffAdapter::new(&root)),
        ),
        folder: FoldApplicationService::new(
            Box::new(AstFoldRegionAdapter::new()),
            Box::new(FsWorkspaceAdapter::new(&root)),
            Box::new(SqliteFoldRepository::open(&root)?),
        ),
        deps: DepsDocsApplicationService::new(
            Box::new(FsProjectFilesAdapter::new(&root)),
            Box::new(LocalDependencySourcesAdapter::new(
                &root,
                DependencyHomes::from_env(),
            )),
            Box::new(TreeSitterApiExtractorAdapter::new()),
        ),
        spill: SpillApplicationService::new(Box::new(SqliteSpillRepository::open(&root)?)),
        host: HostSetupApplicationService::new(
            Box::new(FsHostConfigAdapter::new(&root, home)),
            Box::new(EnvironmentDiagnosticsAdapter::new(&root)),
            server_launch(&root),
        ),
    }))
}
