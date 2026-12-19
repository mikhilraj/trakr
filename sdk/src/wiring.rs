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
Purpose: Describes how agent hosts start this binary as an MCP server for `root`: the server name,
the command and its arguments. The host setup service writes this description into each agent
host's config file. It sits in the composition root, which owns wiring and process start-up.

Parameters:
- `root` - the repository root the launched server will serve

Transformation Logic: `server_launch` takes the path of the running executable (falling back to the
product name when the path cannot be read) as the command, and builds the argument list
`mcp --root <root>` from `root`.

Return Value: `ServerLaunch`, owned by the caller, holding the product name as the server name, the
command (the executable path or the product name) and the arguments `mcp --root <root>`.

Error Handling: `server_launch` returns no error; when the executable path cannot be read it falls
back to the product name, which a host resolves through `PATH`.

Side Effects: `server_launch` reads the path of the running executable through
`std::env::current_exe`; it writes nothing.

Thread Safety: `server_launch` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once.

Usage Context:
- called by `build_engine` to tell the host setup service how hosts should start this binary
- exercised end to end by `sdk/tests/e2e.rs` through the `connect` command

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
Purpose: Builds the engine for one repository root by constructing every infrastructure adapter and
handing it to the application service that owns its port, so the presentation layer only ever sees
the finished `Engine`. It sits in the composition root, which owns wiring and process start-up.

Parameters:
- `root` - the repository root every adapter is bound to

Transformation Logic: `build_engine` reads the user's home directory from `HOME` (or `USERPROFILE`),
opens the SQLite repositories under `root`, creates the filesystem, git, tree-sitter and dependency
adapters, and assembles them into `EngineParts` for `Engine::new`.

Return Value: `Result<Engine, EngineError>`, carrying the ready engine on success or the error of
the first repository that could not be opened.

Error Handling: `build_engine` propagates the `EngineError` of the first SQLite repository that
cannot be opened with `?`; no adapter is retried, and the other adapters cannot fail at
construction.

Side Effects: `build_engine` reads the `HOME` or `USERPROFILE` environment variable and creates or
opens the local SQLite databases under `root`.

Thread Safety: `build_engine` is a free function that keeps no global or static mutable state; each
call builds an independent engine.

Usage Context:
- passed by `main` to `bridge_presentation::run` as the engine factory
- exercised end to end by `sdk/tests/e2e.rs`, which runs the built binary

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
