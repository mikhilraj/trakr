//! Finds the exact locked version of a package in local caches only:
//!
//! - Cargo: `<cargo home>/registry/src/*/<name>-<version>/` or `vendor/`
//! - npm: the lockfile's `node_modules/...` location (`.d.ts` typings first), `@types/` fallback
//! - PyPI: `<venv>/lib/python*/site-packages/` via the `<name>-<version>.dist-info` record
//! - Gradle: unpacked sources under the sources dir or `<gradle home>/caches/modules-2/files-2.1/`
//! - SwiftPM: `.build/checkouts/<identity>/`

use std::fs;
use std::path::{Component, Path, PathBuf};

use deps_domain::{DependencySources, LockedPackage, PackageSource};
use shared_api_domain::identity::{ENV_CARGO_HOME, ENV_GRADLE_HOME, ENV_GRADLE_SOURCES};
use shared_api_domain::limits::{MAX_DEPENDENCY_FILES, MAX_DEPENDENCY_SOURCE_BYTES};
use shared_api_domain::{Ecosystem, EngineError, ErrorCode};

/// Directories never scanned inside a package.
const SKIPPED_DIRS: [&str; 12] = [
    "tests",
    "test",
    "__tests__",
    "benches",
    "examples",
    "node_modules",
    ".git",
    "target",
    "__pycache__",
    "Tests",
    "testing",
    "docs",
];

/*
Description: Where the local dependency caches live. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the infrastructure layer, which implements domain ports against SQLite,
the filesystem, tree-sitter and git. This keeps the behaviour of `DependencyHomes` explicit for
every caller in the deps module. The deps module resolves lockfile-exact dependency versions and
serves their documentation from local package caches without network access. The surrounding crate
sits in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
tree-sitter and git.

Implements: `Debug` derived for `DependencyHomes`. `Clone` derived for `DependencyHomes`. `Default`
derived for `DependencyHomes`. `PartialEq` derived for `DependencyHomes`. `Eq` derived for
`DependencyHomes`.

Technical Details: `DependencyHomes` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own.

Integration Approach: `DependencyHomes` has the integration approach expected of the deps
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: Building or reading a `DependencyHomes` value costs no more than its
fields; the cost of each method is stated on that method.

Error Handling: `DependencyHomes` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Fields: `DependencyHomes` has `cargo_home` (`Option<PathBuf>`), `gradle_home` (`Option<PathBuf>`),
`gradle_sources` (`Option<PathBuf>`), `virtual_env` (`Option<PathBuf>`).

Methods:
- `from_env` - from env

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
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DependencyHomes {
    pub cargo_home: Option<PathBuf>,
    pub gradle_home: Option<PathBuf>,
    pub gradle_sources: Option<PathBuf>,
    pub virtual_env: Option<PathBuf>,
}

impl DependencyHomes {
    /*
    Description: Product overrides first, then each tool's own variable, then the default under
    `$HOME`. It belongs to the deps module, which resolves lockfile-exact dependency versions and
    serves their documentation from local package caches without network access. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `DependencyHomes::from_env` reads environment variables, so its result depends on
    that external state as well as on its arguments.

    External Operations:
    - `DependencyHomes::from_env` reads environment variables

    Data Serialization: `DependencyHomes::from_env` derives its result from its inputs and the
    external state it reads; it does not convert between a stored or wire form and domain values.

    Validation Steps:
    - `DependencyHomes::from_env` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `DependencyHomes::from_env` reads environment variables

    Technical Errors:
    - `DependencyHomes::from_env` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `DependencyHomes::from_env` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `DependencyHomes::from_env` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `DependencyHomes::from_env` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `DependencyHomes::from_env` is an associated function with no receiver and keeps
    no global or static mutable state, so concurrent calls with independent arguments are safe.

    Retry Handling: `DependencyHomes::from_env` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `DependencyHomes::from_env` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `DependencyHomes::from_env` takes no arguments.

    Returns: `DependencyHomes`, owned by the caller.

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
    pub fn from_env() -> DependencyHomes {
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let home = var("HOME").or_else(|| var("USERPROFILE"));
        DependencyHomes {
            cargo_home: var(ENV_CARGO_HOME)
                .or_else(|| var("CARGO_HOME"))
                .or_else(|| home.as_ref().map(|h| h.join(".cargo"))),
            gradle_home: var(ENV_GRADLE_HOME)
                .or_else(|| var("GRADLE_USER_HOME"))
                .or_else(|| home.as_ref().map(|h| h.join(".gradle"))),
            gradle_sources: var(ENV_GRADLE_SOURCES),
            virtual_env: var("VIRTUAL_ENV"),
        }
    }
}

/*
Description: `LocalDependencySourcesAdapter` is the local dependency sources adapter type of the
deps infrastructure layer. It belongs to the deps module, which resolves lockfile-exact dependency
versions and serves their documentation from local package caches without network access. It sits in
the infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
and git. This keeps the behaviour of `LocalDependencySourcesAdapter` explicit for every caller in
the deps module. The deps module resolves lockfile-exact dependency versions and serves their
documentation from local package caches without network access.

Implements: `DependencySources` - implemented in this file for `LocalDependencySourcesAdapter`.

Technical Details: `LocalDependencySourcesAdapter` follows the workspace rules for layering, typed
errors and no inline literals, and depends only on the layers below its own.

Integration Approach: `LocalDependencySourcesAdapter` has the integration approach expected of the
deps infrastructure layer and adds no special behaviour of its own.

Performance Considerations: Building or reading a `LocalDependencySourcesAdapter` value costs no
more than its fields; the cost of each method is stated on that method.

Error Handling: `LocalDependencySourcesAdapter` itself has no failure mode; the operations that use
it return `Result` values with the engine error codes.

Fields: `LocalDependencySourcesAdapter` has `root` (`PathBuf`), `homes` (`DependencyHomes`).

Methods:
- `new` - new
- `cargo` - cargo
- `npm` - npm
- `site_packages` - site packages
- `pypi` - pypi
- `gradle` - gradle
- `swift` - swift
- `locate` - locate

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
pub struct LocalDependencySourcesAdapter {
    root: PathBuf,
    homes: DependencyHomes,
}

impl LocalDependencySourcesAdapter {
    /*
    Description: The method `LocalDependencySourcesAdapter::new` constructs a new value. It belongs
    to the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the infrastructure
    layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `LocalDependencySourcesAdapter::new` reads its inputs, applies the deps rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `LocalDependencySourcesAdapter::new` reads and writes nothing outside memory; it works on its
      arguments

    Data Serialization: `LocalDependencySourcesAdapter::new` derives its result from its inputs; it
    does not convert between a stored or wire form and domain values.

    Validation Steps:
    - `LocalDependencySourcesAdapter::new` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `LocalDependencySourcesAdapter::new` reads and writes nothing outside memory

    Technical Errors:
    - `LocalDependencySourcesAdapter::new` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `LocalDependencySourcesAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `LocalDependencySourcesAdapter::new` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `LocalDependencySourcesAdapter::new` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `LocalDependencySourcesAdapter::new` is an associated function with no receiver
    and keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Retry Handling: `LocalDependencySourcesAdapter::new` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `LocalDependencySourcesAdapter::new` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `impl Into<PathBuf>`, accepted generically through `impl Trait`
    - `homes` - the homes of type `DependencyHomes`, taken by value

    Returns: `LocalDependencySourcesAdapter`, owned by the caller.

    Generics: `root` is `impl Into<PathBuf>`, so each call is monomorphised for the concrete
    argument type.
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
    pub fn new(root: impl Into<PathBuf>, homes: DependencyHomes) -> LocalDependencySourcesAdapter {
        LocalDependencySourcesAdapter {
            root: root.into(),
            homes,
        }
    }

    /*
    Description: The method `LocalDependencySourcesAdapter::cargo` computes the cargo result from
    its arguments. It belongs to the deps module, which resolves lockfile-exact dependency versions
    and serves their documentation from local package caches without network access. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `LocalDependencySourcesAdapter::cargo` reads the Cargo registry cache and the
    project's `vendor/` directory, so its result depends on that external state as well as on its
    arguments.

    External Operations:
    - `LocalDependencySourcesAdapter::cargo` touches the filesystem under the workspace or cache
      root

    Data Serialization: `LocalDependencySourcesAdapter::cargo` derives its result from its inputs
    and the external state it reads; it does not convert between a stored or wire form and domain
    values.

    Validation Steps:
    - Check `let Some(home) = &self.homes.cargo_home` and take the early branch when it holds.

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `LocalDependencySourcesAdapter::cargo` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `LocalDependencySourcesAdapter::cargo` is infallible and returns no
    `Result`.

    Pre/Post Conditions: Before the call the inputs of `LocalDependencySourcesAdapter::cargo` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `LocalDependencySourcesAdapter::cargo` cost is dominated by filesystem reads, which
    grow linearly with the bytes it touches.

    Thread Safety: `LocalDependencySourcesAdapter::cargo` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Retry Handling: `LocalDependencySourcesAdapter::cargo` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `LocalDependencySourcesAdapter::cargo` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `pkg` - the pkg of type `&LockedPackage`, borrowed for the duration of the call
    - `searched` - the searched of type `&mut Vec<PathBuf>`, borrowed for the duration of the call

    Returns: `Option<PackageSource>`, which is `None` when there is nothing to return.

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
    fn cargo(&self, pkg: &LockedPackage, searched: &mut Vec<PathBuf>) -> Option<PackageSource> {
        let dir_name = format!("{}-{}", pkg.name, pkg.version);
        let mut candidates = Vec::new();
        if let Some(home) = &self.homes.cargo_home {
            let registry = home.join("registry").join("src");
            searched.extend(safe_join(&registry.join("*"), &dir_name));
            for index in sorted_dirs(&registry) {
                candidates.extend(safe_join(&index, &dir_name));
            }
        }
        let vendor = self.root.join("vendor");
        candidates.extend(safe_join(&vendor, &dir_name));
        candidates.extend(safe_join(&vendor, &pkg.name));
        searched.extend(safe_join(&vendor, &dir_name));
        let dir = candidates
            .into_iter()
            .find(|c| c.join("Cargo.toml").is_file())?;
        let is_rust = |p: &Path| ext(p, &["rs"]);
        // The manifest's `[lib] path` wins (e.g. `binding_rust/lib.rs`), then `src/`, then
        // the whole crate.
        let lib_dir = fs::read_to_string(dir.join("Cargo.toml"))
            .ok()
            .and_then(|manifest| cargo_lib_path(&manifest))
            .and_then(|path| safe_join(&dir, &path))
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .filter(|parent| parent.starts_with(&dir));
        let files = [lib_dir, safe_join(&dir, "src"), Some(dir.clone())]
            .into_iter()
            .flatten()
            .map(|scan| collect(&scan, &is_rust))
            .find(|files| !files.is_empty())
            .unwrap_or_default();
        Some(source(&dir, files))
    }

    /*
    Description: The method `LocalDependencySourcesAdapter::npm` computes the npm result from its
    arguments. It belongs to the deps module, which resolves lockfile-exact dependency versions and
    serves their documentation from local package caches without network access. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `LocalDependencySourcesAdapter::npm` reads the project's `node_modules/` directory,
    so its result depends on that external state as well as on its arguments.

    External Operations:
    - `LocalDependencySourcesAdapter::npm` reads the project's `node_modules/` directory

    Data Serialization: `LocalDependencySourcesAdapter::npm` derives its result from its inputs and
    the external state it reads; it does not convert between a stored or wire form and domain
    values.

    Validation Steps:
    - Check `dir.join("package.json").is_file()` and take the early branch when it holds.
    - Check `!typings.is_empty()` and take the early branch when it holds.
    - Check `!sources.is_empty()` and take the early branch when it holds.

    Side Effects:
    - `LocalDependencySourcesAdapter::npm` reads the project's `node_modules/` directory

    Technical Errors:
    - `LocalDependencySourcesAdapter::npm` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `LocalDependencySourcesAdapter::npm` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `LocalDependencySourcesAdapter::npm` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: The cost of `LocalDependencySourcesAdapter::npm` is dominated by I/O: it reads the
    project's `node_modules/` directory.

    Thread Safety: `LocalDependencySourcesAdapter::npm` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Retry Handling: `LocalDependencySourcesAdapter::npm` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `LocalDependencySourcesAdapter::npm` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `pkg` - the pkg of type `&LockedPackage`, borrowed for the duration of the call
    - `searched` - the searched of type `&mut Vec<PathBuf>`, borrowed for the duration of the call

    Returns: `Option<PackageSource>`, which is `None` when there is nothing to return.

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
    fn npm(&self, pkg: &LockedPackage, searched: &mut Vec<PathBuf>) -> Option<PackageSource> {
        let location = pkg
            .location
            .clone()
            .unwrap_or_else(|| format!("node_modules/{}", pkg.name));
        let dir = safe_join(&self.root, &location)?;
        searched.push(dir.clone());
        let is_typing = |p: &Path| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name.ends_with(".d.ts") || name.ends_with(".d.mts") || name.ends_with(".d.cts")
        };
        if dir.join("package.json").is_file() {
            let typings = collect(&dir, &is_typing);
            if !typings.is_empty() {
                return Some(source(&dir, typings));
            }
            let sources = collect(&dir, &|p| ext(p, &["ts", "tsx"]));
            if !sources.is_empty() {
                return Some(source(&dir, sources));
            }
        }
        // DefinitelyTyped fallback: @scope/name → @types/scope__name.
        let types_name = pkg.name.trim_start_matches('@').replace('/', "__");
        let types = safe_join(&self.root.join("node_modules").join("@types"), &types_name)?;
        searched.push(types.clone());
        let typings = collect(&types, &is_typing);
        (!typings.is_empty()).then(|| source(&types, typings))
    }

    /*
    Description: The method `LocalDependencySourcesAdapter::site_packages` returns the site
    packages. It belongs to the deps module, which resolves lockfile-exact dependency versions and
    serves their documentation from local package caches without network access. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `LocalDependencySourcesAdapter::site_packages` lists the virtual environment
    directories, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `LocalDependencySourcesAdapter::site_packages` lists the virtual environment directories

    Data Serialization: `LocalDependencySourcesAdapter::site_packages` derives its result from its
    inputs and the external state it reads; it does not convert between a stored or wire form and
    domain values.

    Validation Steps:
    - `LocalDependencySourcesAdapter::site_packages` performs no runtime validation; typed inputs
      carry every invariant

    Side Effects:
    - `LocalDependencySourcesAdapter::site_packages` lists the virtual environment directories

    Technical Errors:
    - `LocalDependencySourcesAdapter::site_packages` raises no technical error of its own; it never
      returns `Result`

    Domain Errors: None. `LocalDependencySourcesAdapter::site_packages` is infallible and returns no
    `Result`.

    Pre/Post Conditions: Before the call the inputs of
    `LocalDependencySourcesAdapter::site_packages` are well-typed values; after a successful call
    the result satisfies the invariants of its type and the inputs are unchanged.

    Performance: `LocalDependencySourcesAdapter::site_packages` runs in time linear in the size of
    its input collections and allocates only the values it returns.

    Thread Safety: `LocalDependencySourcesAdapter::site_packages` takes `&self` and does not mutate
    shared state through it, so concurrent calls on a shared reference are as safe as the receiver
    type allows.

    Retry Handling: `LocalDependencySourcesAdapter::site_packages` does not retry; a failure is
    returned to the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `LocalDependencySourcesAdapter::site_packages` follows the workspace rules
    for layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `LocalDependencySourcesAdapter::site_packages` takes no arguments besides the
    `&self` receiver.

    Returns: `Vec<PathBuf>`, owned by the caller.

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
    fn site_packages(&self) -> Vec<PathBuf> {
        let mut venvs: Vec<PathBuf> = [".venv", "venv", "env"]
            .iter()
            .map(|v| self.root.join(v))
            .collect();
        venvs.extend(self.homes.virtual_env.clone());
        let mut out = Vec::new();
        for venv in venvs {
            out.push(venv.join("Lib").join("site-packages"));
            for lib in sorted_dirs(&venv.join("lib")) {
                out.push(lib.join("site-packages"));
            }
        }
        out.into_iter().filter(|p| p.is_dir()).collect()
    }

    /*
    Description: The method `LocalDependencySourcesAdapter::pypi` computes the pypi result from its
    arguments. It belongs to the deps module, which resolves lockfile-exact dependency versions and
    serves their documentation from local package caches without network access. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `LocalDependencySourcesAdapter::pypi` reads `site-packages` directories and their
    `dist-info` files, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `LocalDependencySourcesAdapter::pypi` touches the filesystem under the workspace or cache root

    Data Serialization: `LocalDependencySourcesAdapter::pypi` derives its result from its inputs and
    the external state it reads; it does not convert between a stored or wire form and domain
    values.

    Validation Steps:
    - Check `site_packages.is_empty()` and take the early branch when it holds.
    - Check `modules.is_empty()` and take the early branch when it holds.
    - Check `!top.is_empty() && !top.ends_with(".dist-info") && !modules.contains(&top)` and take
      the early branch when it holds.
    - Check `modules.is_empty()` and take the early branch when it holds.

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `LocalDependencySourcesAdapter::pypi` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `LocalDependencySourcesAdapter::pypi` is infallible and returns no
    `Result`.

    Pre/Post Conditions: Before the call the inputs of `LocalDependencySourcesAdapter::pypi` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `LocalDependencySourcesAdapter::pypi` cost is dominated by filesystem reads, which
    grow linearly with the bytes it touches.

    Thread Safety: `LocalDependencySourcesAdapter::pypi` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Retry Handling: `LocalDependencySourcesAdapter::pypi` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `LocalDependencySourcesAdapter::pypi` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `pkg` - the pkg of type `&LockedPackage`, borrowed for the duration of the call
    - `searched` - the searched of type `&mut Vec<PathBuf>`, borrowed for the duration of the call

    Returns: `Option<PackageSource>`, which is `None` when there is nothing to return.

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
    fn pypi(&self, pkg: &LockedPackage, searched: &mut Vec<PathBuf>) -> Option<PackageSource> {
        let wanted = normalize(&format!("{}-{}", pkg.name, pkg.version));
        let site_packages = self.site_packages();
        if site_packages.is_empty() {
            searched.push(self.root.join(".venv/lib/python*/site-packages"));
        }
        for site in site_packages {
            searched.extend(safe_join(
                &site,
                &format!("{}-{}.dist-info", pkg.name, pkg.version),
            ));
            let Some(dist_info) = sorted_dirs(&site).into_iter().find(|d| {
                d.file_name()
                    .and_then(|n| n.to_str())
                    .and_then(|n| n.strip_suffix(".dist-info"))
                    .is_some_and(|n| normalize(n) == wanted)
            }) else {
                continue;
            };
            let mut modules: Vec<String> = fs::read_to_string(dist_info.join("top_level.txt"))
                .map(|t| {
                    t.lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            if modules.is_empty() {
                let record = fs::read_to_string(dist_info.join("RECORD")).unwrap_or_default();
                for line in record.lines() {
                    let path = line.split(',').next().unwrap_or("");
                    if !(path.ends_with(".py") || path.ends_with(".pyi")) || path.starts_with("..")
                    {
                        continue;
                    }
                    let top = path.split('/').next().unwrap_or("");
                    let top = top
                        .trim_end_matches(".pyi")
                        .trim_end_matches(".py")
                        .to_string();
                    if !top.is_empty() && !top.ends_with(".dist-info") && !modules.contains(&top) {
                        modules.push(top);
                    }
                }
            }
            if modules.is_empty() {
                modules.push(normalize(&pkg.name));
            }
            let mut files = Vec::new();
            for module in &modules {
                for candidate in [module.clone(), format!("{module}-stubs")] {
                    // `top_level.txt` and `RECORD` are package-supplied text: a module name
                    // that is absolute or climbs out with `..` never leaves `site`.
                    let Some(dir) = safe_join(&site, &candidate) else {
                        continue;
                    };
                    if dir.is_dir() {
                        let stubs = collect(&dir, &|p| ext(p, &["pyi"]));
                        files.extend(if stubs.is_empty() {
                            collect(&dir, &|p| ext(p, &["py"]))
                        } else {
                            stubs
                        });
                    }
                    for single in [format!("{candidate}.pyi"), format!("{candidate}.py")] {
                        let Some(file) = safe_join(&site, &single) else {
                            continue;
                        };
                        if file.is_file() {
                            files.push(file.to_string_lossy().into_owned());
                            break;
                        }
                    }
                }
            }
            if !files.is_empty() {
                files.truncate(MAX_DEPENDENCY_FILES);
                return Some(source(&site, files));
            }
        }
        None
    }

    /*
    Description: The method `LocalDependencySourcesAdapter::gradle` computes the gradle result from
    its arguments. It belongs to the deps module, which resolves lockfile-exact dependency versions
    and serves their documentation from local package caches without network access. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `LocalDependencySourcesAdapter::gradle` reads the Gradle sources directory and cache,
    so its result depends on that external state as well as on its arguments.

    External Operations:
    - `LocalDependencySourcesAdapter::gradle` reads the Gradle sources directory and cache

    Data Serialization: `LocalDependencySourcesAdapter::gradle` derives its result from its inputs
    and the external state it reads; it does not convert between a stored or wire form and domain
    values.

    Validation Steps:
    - Check `let Some(dir) = &self.homes.gradle_sources` and take the early branch when it holds.
    - Check `let Some(home) = &self.homes.gradle_home` and take the early branch when it holds.
    - Check `!files.is_empty()` and take the early branch when it holds.

    Side Effects:
    - `LocalDependencySourcesAdapter::gradle` reads the Gradle sources directory and cache

    Technical Errors:
    - `LocalDependencySourcesAdapter::gradle` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `LocalDependencySourcesAdapter::gradle` is infallible and returns no
    `Result`.

    Pre/Post Conditions: Before the call the inputs of `LocalDependencySourcesAdapter::gradle` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `LocalDependencySourcesAdapter::gradle` runs in time linear in the size of its
    input collections and allocates only the values it returns.

    Thread Safety: `LocalDependencySourcesAdapter::gradle` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Retry Handling: `LocalDependencySourcesAdapter::gradle` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `LocalDependencySourcesAdapter::gradle` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `pkg` - the pkg of type `&LockedPackage`, borrowed for the duration of the call
    - `searched` - the searched of type `&mut Vec<PathBuf>`, borrowed for the duration of the call

    Returns: `Option<PackageSource>`, which is `None` when there is nothing to return.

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
    fn gradle(&self, pkg: &LockedPackage, searched: &mut Vec<PathBuf>) -> Option<PackageSource> {
        let (group, artifact) = pkg.name.split_once(':')?;
        let mut candidates = Vec::new();
        if let Some(dir) = &self.homes.gradle_sources {
            candidates.extend(safe_join(
                dir,
                &format!("{group}/{artifact}/{}", pkg.version),
            ));
            candidates.extend(safe_join(dir, &format!("{artifact}-{}", pkg.version)));
            candidates.extend(safe_join(
                dir,
                &format!("{artifact}-{}-sources", pkg.version),
            ));
        }
        if let Some(home) = &self.homes.gradle_home
            && let Some(cache) = safe_join(
                &home.join("caches/modules-2/files-2.1"),
                &format!("{group}/{artifact}/{}", pkg.version),
            )
        {
            candidates.extend(sorted_dirs(&cache));
            candidates.push(cache);
        }
        searched.extend(candidates.iter().cloned());
        let is_kotlin = |p: &Path| ext(p, &["kt", "kts"]);
        for dir in candidates {
            let files = collect(&dir, &is_kotlin);
            if !files.is_empty() {
                return Some(source(&dir, files));
            }
        }
        None
    }

    /*
    Description: The method `LocalDependencySourcesAdapter::swift` computes the swift result from
    its arguments. It belongs to the deps module, which resolves lockfile-exact dependency versions
    and serves their documentation from local package caches without network access. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `LocalDependencySourcesAdapter::swift` reads the project's `.build/checkouts/`
    directory, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `LocalDependencySourcesAdapter::swift` reads the project's `.build/checkouts/` directory

    Data Serialization: `LocalDependencySourcesAdapter::swift` derives its result from its inputs
    and the external state it reads; it does not convert between a stored or wire form and domain
    values.

    Validation Steps:
    - Check `sources.is_dir()` and take the early branch when it holds.

    Side Effects:
    - `LocalDependencySourcesAdapter::swift` reads the project's `.build/checkouts/` directory

    Technical Errors:
    - `LocalDependencySourcesAdapter::swift` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `LocalDependencySourcesAdapter::swift` is infallible and returns no
    `Result`.

    Pre/Post Conditions: Before the call the inputs of `LocalDependencySourcesAdapter::swift` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: The cost of `LocalDependencySourcesAdapter::swift` is dominated by I/O: it reads
    the project's `.build/checkouts/` directory.

    Thread Safety: `LocalDependencySourcesAdapter::swift` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Retry Handling: `LocalDependencySourcesAdapter::swift` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `LocalDependencySourcesAdapter::swift` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `pkg` - the pkg of type `&LockedPackage`, borrowed for the duration of the call
    - `searched` - the searched of type `&mut Vec<PathBuf>`, borrowed for the duration of the call

    Returns: `Option<PackageSource>`, which is `None` when there is nothing to return.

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
    fn swift(&self, pkg: &LockedPackage, searched: &mut Vec<PathBuf>) -> Option<PackageSource> {
        let checkouts = self.root.join(".build").join("checkouts");
        let candidates: Vec<PathBuf> = [pkg.name.clone(), pkg.name.to_lowercase()]
            .iter()
            .filter_map(|name| safe_join(&checkouts, name))
            .collect();
        searched.extend(candidates.first().cloned());
        let dir = candidates.into_iter().find(|d| d.is_dir()).or_else(|| {
            sorted_dirs(&checkouts).into_iter().find(|d| {
                d.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case(&pkg.name))
            })
        })?;
        let scan = match safe_join(&dir, "Sources") {
            Some(sources) if sources.is_dir() => sources,
            _ => dir.clone(),
        };
        let files = collect(&scan, &|p| ext(p, &["swift"]));
        (!files.is_empty()).then(|| source(&dir, files))
    }
}

impl DependencySources for LocalDependencySourcesAdapter {
    /*
    Description: The method `LocalDependencySourcesAdapter::locate` computes the locate result from
    its arguments. It belongs to the deps module, which resolves lockfile-exact dependency versions
    and serves their documentation from local package caches without network access. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `LocalDependencySourcesAdapter::locate` reads the local package caches of the
    package's ecosystem, so its result depends on that external state as well as on its arguments.

    External Operations:
    - `LocalDependencySourcesAdapter::locate` reads the local package caches of the package's
      ecosystem

    Data Serialization: `LocalDependencySourcesAdapter::locate` derives its result from its inputs
    and the external state it reads; it does not convert between a stored or wire form and domain
    values.

    Validation Steps:
    - `LocalDependencySourcesAdapter::locate` performs no runtime validation; typed inputs carry
      every invariant

    Side Effects:
    - `LocalDependencySourcesAdapter::locate` reads the local package caches of the package's
      ecosystem

    Technical Errors:
    - `EngineError` with code `DependencySourceMissing`, returned when the dependency source missing
      case occurs

    Domain Errors:
    - `EngineError` with code `DependencySourceMissing`, returned when the dependency source missing
      case occurs

    Pre/Post Conditions: Before the call the inputs of `LocalDependencySourcesAdapter::locate` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `LocalDependencySourcesAdapter::locate` runs in time linear in the size of its
    input collections and allocates only the values it returns.

    Thread Safety: `LocalDependencySourcesAdapter::locate` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Retry Handling: `LocalDependencySourcesAdapter::locate` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `LocalDependencySourcesAdapter::locate` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `package` - the package of type `&LockedPackage`, borrowed for the duration of the call

    Returns: `Result<PackageSource, EngineError>`, carrying `PackageSource` on success or
    `EngineError` when the operation is refused.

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
    fn locate(&self, package: &LockedPackage) -> Result<PackageSource, EngineError> {
        let mut searched = Vec::new();
        let found = match package.ecosystem {
            Ecosystem::Cargo => self.cargo(package, &mut searched),
            Ecosystem::Npm => self.npm(package, &mut searched),
            Ecosystem::Pypi => self.pypi(package, &mut searched),
            Ecosystem::Gradle => self.gradle(package, &mut searched),
            Ecosystem::SwiftPm => self.swift(package, &mut searched),
        };
        found.ok_or_else(|| {
            let hint = match package.ecosystem {
                Ecosystem::Cargo => "run `cargo fetch` once while online",
                Ecosystem::Npm => "run your package manager's install",
                Ecosystem::Pypi => {
                    "create the virtual environment (uv sync, poetry install or pip install)"
                }
                Ecosystem::Gradle => "unpack the -sources.jar into the Gradle sources directory",
                Ecosystem::SwiftPm => "run `swift package resolve`",
            };
            EngineError::new(
                ErrorCode::DependencySourceMissing,
                format!(
                    "no local source for {} {} ({hint}); searched: {}",
                    package.name,
                    package.version,
                    searched
                        .iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )
        })
    }
}

/*
Purpose: The `path` of a manifest's `(lib)` table. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the infrastructure layer, which implements domain ports against SQLite,
the filesystem, tree-sitter and git.

Parameters:
- `manifest` - the manifest of type `&str`, borrowed for the duration of the call

Transformation Logic: `cargo_lib_path` derives its result from its inputs; it does not convert
between a stored or wire form and domain values. This keeps the behaviour of `cargo_lib_path`
explicit for every caller in the deps module.

Return Value: `Option<String>`, which is `None` when there is nothing to return. The caller owns the
returned value and may keep it after `cargo_lib_path` ends.

Error Handling: `cargo_lib_path` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `cargo_lib_path`
explicit for every caller in the deps module.

Side Effects: None beyond building its return value; `cargo_lib_path` reads and writes nothing
outside memory.

Thread Safety: `cargo_lib_path` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the adapter code in this file when it needs cargo lib path
- not referenced directly by any test

Panics: None. `cargo_lib_path` does not panic.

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
fn cargo_lib_path(manifest: &str) -> Option<String> {
    let mut in_lib = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_lib = line == "[lib]";
            continue;
        }
        if in_lib
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "path"
        {
            return Some(value.trim().trim_matches('"').to_string());
        }
    }
    None
}

/*
Purpose: Joins a package-supplied relative path onto a trusted base directory, refusing any path
that could leave the base. Lockfile names, versions and locations, a manifest's `[lib] path` and the
`top_level.txt` and `RECORD` lines of a wheel are all untrusted text, so every join of such text
goes through this function.

Parameters:
- `base` - the trusted directory the result must stay inside
- `rel` - the untrusted relative path to join onto `base`

Transformation Logic: `rel` is refused when it is empty, holds a NUL byte, is absolute, or has any
`..`, root or drive-prefix component. When `base` exists, the joined path (or, if it does not exist
yet, its nearest existing ancestor) is canonicalized and must start with the canonicalized `base`,
so a symlink inside the package cannot point the result outside it.

Return Value: `Some(base.join(rel))` when the join is safe; `None` when `rel` is malformed, climbs
out of `base`, or resolves outside `base` through a symlink.

Error Handling: Every refusal, and every canonicalization failure, is reported as `None`; the caller
treats the candidate as absent, so a hostile package simply has no source.

Side Effects: Reads filesystem metadata to canonicalize `base` and the joined path; writes nothing.

Thread Safety: A free function without shared state, safe to call from several threads at once.

Usage Context:
- every lookup of a package directory or file in this adapter, for all five ecosystems

Panics: None. `safe_join` does not panic.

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
fn safe_join(base: &Path, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.contains('\0') {
        return None;
    }
    let rel_path = Path::new(rel);
    let mut has_normal = false;
    if rel_path.is_absolute() {
        return None;
    }
    for component in rel_path.components() {
        match component {
            Component::Normal(_) => has_normal = true,
            Component::CurDir => {}
            _ => return None,
        }
    }
    if !has_normal {
        return None;
    }
    let joined = base.join(rel_path);
    let Ok(canonical_base) = base.canonicalize() else {
        // Nothing exists under a missing base, so no symlink can redirect the join.
        return Some(joined);
    };
    let existing = joined.ancestors().find(|p| p.symlink_metadata().is_ok())?;
    let canonical = existing.canonicalize().ok()?;
    canonical.starts_with(&canonical_base).then_some(joined)
}

/*
Purpose: The function `normalize` computes the normalize result from its arguments. It belongs to
the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `name` - the name of type `&str`, borrowed for the duration of the call

Transformation Logic: `normalize` derives its result from its inputs; it does not convert between a
stored or wire form and domain values. This keeps the behaviour of `normalize` explicit for every
caller in the deps module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `normalize` ends. No partially built value is ever returned.

Error Handling: `normalize` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `normalize` explicit for
every caller in the deps module.

Side Effects: None beyond building its return value; `normalize` reads and writes nothing outside
memory.

Thread Safety: `normalize` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the adapter code in this file when it needs normalize
- not referenced directly by any test

Panics: None. `normalize` does not panic.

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
fn normalize(name: &str) -> String {
    deps_domain::normalize_pypi(name)
}

/*
Purpose: The function `ext` computes the ext result from its arguments. It belongs to the deps
module, which resolves lockfile-exact dependency versions and serves their documentation from local
package caches without network access. It sits in the infrastructure layer, which implements domain
ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `path` - the path of type `&Path`, borrowed for the duration of the call
- `exts` - the exts of type `&[&str]`, borrowed for the duration of the call

Transformation Logic: `ext` derives its result from its inputs; it does not convert between a stored
or wire form and domain values. This keeps the behaviour of `ext` explicit for every caller in the
deps module.

Return Value: `bool`, true when the condition holds and false otherwise. The caller owns the
returned value and may keep it after `ext` ends.

Error Handling: `ext` has no failure path that returns an error; inputs that cannot be handled fall
back to a well-defined default value. This keeps the behaviour of `ext` explicit for every caller in
the deps module.

Side Effects: None beyond building its return value; `ext` reads and writes nothing outside memory.

Thread Safety: `ext` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Usage Context:
- called by the adapter code in this file when it needs ext
- not referenced directly by any test

Panics: None. `ext` does not panic.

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
fn ext(path: &Path, exts: &[&str]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| exts.contains(&e))
}

/*
Purpose: The function `source` computes the source result from its arguments. It belongs to the deps
module, which resolves lockfile-exact dependency versions and serves their documentation from local
package caches without network access. It sits in the infrastructure layer, which implements domain
ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call
- `files` - the files of type `Vec<String>`, taken by value

Transformation Logic: `source` derives its result from its inputs; it does not convert between a
stored or wire form and domain values. This keeps the behaviour of `source` explicit for every
caller in the deps module.

Return Value: `PackageSource`, owned by the caller. The caller owns the returned value and may keep
it after `source` ends. No partially built value is ever returned.

Error Handling: `source` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `source` explicit for every
caller in the deps module.

Side Effects: None beyond building its return value; `source` reads and writes nothing outside
memory.

Thread Safety: `source` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the adapter code in this file when it needs source
- not referenced directly by any test

Panics: None. `source` does not panic.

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
fn source(root: &Path, files: Vec<String>) -> PackageSource {
    PackageSource {
        root: root.to_string_lossy().into_owned(),
        files,
    }
}

/*
Purpose: The function `sorted_dirs` computes the sorted dirs result from its arguments. It belongs
to the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `dir` - the dir of type `&Path`, borrowed for the duration of the call

Transformation Logic: `sorted_dirs` derives its result from its inputs and the external state it
reads; it does not convert between a stored or wire form and domain values. This keeps the behaviour
of `sorted_dirs` explicit for every caller in the deps module.

Return Value: `Vec<PathBuf>`, owned by the caller. The caller owns the returned value and may keep
it after `sorted_dirs` ends. No partially built value is ever returned.

Error Handling: `sorted_dirs` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `sorted_dirs`
explicit for every caller in the deps module.

Side Effects: `sorted_dirs` touches the filesystem under the workspace or cache root.

Thread Safety: `sorted_dirs` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the adapter code in this file when it needs sorted dirs
- not referenced directly by any test

Panics: None. `sorted_dirs` does not panic.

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
fn sorted_dirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    dirs.sort();
    dirs
}

/*
Purpose: Source files under `dir` accepted by `keep`, bounded by the file and byte caps. It belongs
to the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `dir` - the dir of type `&Path`, borrowed for the duration of the call
- `keep` - the file filter: a borrowed closure that is given each file path and returns `true` to
  keep it

Transformation Logic: `collect` derives its result from its inputs and the external state it reads;
it does not convert between a stored or wire form and domain values. This keeps the behaviour of
`collect` explicit for every caller in the deps module.

Return Value: `Vec<String>`, owned by the caller. The caller owns the returned value and may keep it
after `collect` ends. No partially built value is ever returned.

Error Handling: `collect` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `collect` explicit for every
caller in the deps module.

Side Effects: `collect` touches the filesystem under the workspace or cache root.

Thread Safety: `collect` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the adapter code in this file when it needs collect
- used in tests to exercise collect without the full engine

Panics: None. `collect` does not panic.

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
fn collect(dir: &Path, keep: &dyn Fn(&Path) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut bytes = 0u64;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| std::cmp::Reverse(e.file_name()));
        for entry in entries {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if file_type.is_dir() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if !SKIPPED_DIRS.contains(&name.as_ref()) && !name.starts_with('.') {
                    stack.push(path);
                }
            } else if file_type.is_file() && keep(&path) {
                bytes += entry.metadata().map(|m| m.len()).unwrap_or(0);
                if out.len() >= MAX_DEPENDENCY_FILES || bytes > MAX_DEPENDENCY_SOURCE_BYTES {
                    return out;
                }
                out.push(path.to_string_lossy().into_owned());
            }
        }
    }
    out.sort();
    out
}
