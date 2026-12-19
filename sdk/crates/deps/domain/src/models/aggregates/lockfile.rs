//! Lockfile parsers for Cargo, npm, pnpm, uv, Poetry, pip, Gradle (lockfile and version
//! catalog) and SwiftPM. Each reads only the subset of its format that pins name + version.

use shared_api_domain::{Ecosystem, EngineError, ErrorCode, Json};

use crate::models::value_objects::locked_package::LockedPackage;

/*
Purpose: A supported lockfile, by its conventional repository-relative path. It belongs to the deps
module, which resolves lockfile-exact dependency versions and serves their documentation from local
package caches without network access. It sits in the domain layer, which holds pure types and rules
and performs no I/O. This keeps the behaviour of `LockfileKind` explicit for every caller in the
deps module. The deps module resolves lockfile-exact dependency versions and serves their
documentation from local package caches without network access. The surrounding crate sits in the
domain layer, which holds pure types and rules and performs no I/O.

Entries:
- `CargoLock` - the cargo lock case
- `PackageLockJson` - the package lock json case
- `PnpmLockYaml` - the pnpm lock yaml case
- `UvLock` - the uv lock case
- `PoetryLock` - the poetry lock case
- `RequirementsTxt` - the requirements txt case
- `GradleLockfile` - the gradle lockfile case
- `VersionsToml` - the versions toml case
- `PackageResolved` - the package resolved case

State Transitions: `LockfileKind` is built once with all its fields and then used read-only until it
is dropped; it holds no state machine of its own. This keeps the behaviour of `LockfileKind`
explicit for every caller in the deps module. The deps module resolves lockfile-exact dependency
versions and serves their documentation from local package caches without network access.

Business Rules:
- `LockfileKind` keeps the deps module rules in one place so every caller applies them the same way
- `LockfileKind` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Entry Data: `LockfileKind` has the entry data expected of the deps domain layer and adds no special
behaviour of its own. This keeps the behaviour of `LockfileKind` explicit for every caller in the
deps module.

Pattern Matching: `LockfileKind` has the pattern matching expected of the deps domain layer and adds
no special behaviour of its own. This keeps the behaviour of `LockfileKind` explicit for every
caller in the deps module. The deps module resolves lockfile-exact dependency versions and serves
their documentation from local package caches without network access.

Serialization: `LockfileKind` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of
`LockfileKind` explicit for every caller in the deps module.

Default Behavior: `LockfileKind` is built once with all its fields and then used read-only until it
is dropped; it holds no state machine of its own.

Implements:
- `CargoLock` - the cargo lock case
- `PackageLockJson` - the package lock json case
- `PnpmLockYaml` - the pnpm lock yaml case
- `UvLock` - the uv lock case
- `PoetryLock` - the poetry lock case
- `RequirementsTxt` - the requirements txt case
- `GradleLockfile` - the gradle lockfile case
- `VersionsToml` - the versions toml case
- `PackageResolved` - the package resolved case

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockfileKind {
    CargoLock,
    PackageLockJson,
    PnpmLockYaml,
    UvLock,
    PoetryLock,
    RequirementsTxt,
    GradleLockfile,
    VersionsToml,
    PackageResolved,
}

impl LockfileKind {
    pub const ALL: [LockfileKind; 9] = [
        LockfileKind::CargoLock,
        LockfileKind::PackageLockJson,
        LockfileKind::PnpmLockYaml,
        LockfileKind::UvLock,
        LockfileKind::PoetryLock,
        LockfileKind::RequirementsTxt,
        LockfileKind::GradleLockfile,
        LockfileKind::VersionsToml,
        LockfileKind::PackageResolved,
    ];

    /*
    Purpose: The method `LockfileKind::path` returns the path. It belongs to the deps module, which
    resolves lockfile-exact dependency versions and serves their documentation from local package
    caches without network access. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Business Rules Applied:
    - `LockfileKind::path` keeps the deps module rules in one place so every caller applies them the
      same way
    - `LockfileKind::path` stays deterministic for the same inputs so repeated agent requests give
      the same answer

    Validation Steps: None. `LockfileKind::path` relies on types that are already validated.

    Side Effects: None. `LockfileKind::path` is pure.

    Domain Errors: None. `LockfileKind::path` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `LockfileKind::path` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `LockfileKind::path` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `LockfileKind::path` takes `self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `LockfileKind::path` keeps the deps module rules in one place so every caller
    applies them the same way. `LockfileKind::path` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters: None. `LockfileKind::path` takes no arguments besides the `self` receiver.

    Returns: `&'static str`, a borrow tied to the receiver.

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
    pub fn path(self) -> &'static str {
        match self {
            LockfileKind::CargoLock => "Cargo.lock",
            LockfileKind::PackageLockJson => "package-lock.json",
            LockfileKind::PnpmLockYaml => "pnpm-lock.yaml",
            LockfileKind::UvLock => "uv.lock",
            LockfileKind::PoetryLock => "poetry.lock",
            LockfileKind::RequirementsTxt => "requirements.txt",
            LockfileKind::GradleLockfile => "gradle.lockfile",
            LockfileKind::VersionsToml => "gradle/libs.versions.toml",
            LockfileKind::PackageResolved => "Package.resolved",
        }
    }

    /*
    Purpose: Other locations the same lockfile is commonly found at. It belongs to the deps module,
    which resolves lockfile-exact dependency versions and serves their documentation from local
    package caches without network access. It sits in the domain layer, which holds pure types and
    rules and performs no I/O.

    Business Rules Applied:
    - `LockfileKind::alternate_paths` keeps the deps module rules in one place so every caller
      applies them the same way
    - `LockfileKind::alternate_paths` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps: None. `LockfileKind::alternate_paths` relies on types that are already
    validated.

    Side Effects: None. `LockfileKind::alternate_paths` is pure.

    Domain Errors: None. `LockfileKind::alternate_paths` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `LockfileKind::alternate_paths` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `LockfileKind::alternate_paths` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `LockfileKind::alternate_paths` takes `self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `LockfileKind::alternate_paths` keeps the deps module rules in one place so
    every caller applies them the same way. `LockfileKind::alternate_paths` stays deterministic for
    the same inputs so repeated agent requests give the same answer.

    Parameters: None. `LockfileKind::alternate_paths` takes no arguments besides the `self`
    receiver.

    Returns: `&'static [&'static str]`, a borrow tied to the receiver.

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
    pub fn alternate_paths(self) -> &'static [&'static str] {
        match self {
            LockfileKind::GradleLockfile => &["app/gradle.lockfile"],
            LockfileKind::PackageResolved => &[".swiftpm/Package.resolved"],
            _ => &[],
        }
    }

    /*
    Purpose: The method `LockfileKind::ecosystem` returns the ecosystem. It belongs to the deps
    module, which resolves lockfile-exact dependency versions and serves their documentation from
    local package caches without network access. It sits in the domain layer, which holds pure types
    and rules and performs no I/O.

    Business Rules Applied:
    - `LockfileKind::ecosystem` keeps the deps module rules in one place so every caller applies
      them the same way
    - `LockfileKind::ecosystem` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Validation Steps: None. `LockfileKind::ecosystem` relies on types that are already validated.

    Side Effects: None. `LockfileKind::ecosystem` is pure.

    Domain Errors: None. `LockfileKind::ecosystem` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `LockfileKind::ecosystem` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `LockfileKind::ecosystem` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `LockfileKind::ecosystem` takes `self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `LockfileKind::ecosystem` keeps the deps module rules in one place so every
    caller applies them the same way. `LockfileKind::ecosystem` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters: None. `LockfileKind::ecosystem` takes no arguments besides the `self` receiver.

    Returns: `Ecosystem`, owned by the caller. The caller owns the returned value and may keep it
    after `LockfileKind::ecosystem` ends.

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
    pub fn ecosystem(self) -> Ecosystem {
        match self {
            LockfileKind::CargoLock => Ecosystem::Cargo,
            LockfileKind::PackageLockJson | LockfileKind::PnpmLockYaml => Ecosystem::Npm,
            LockfileKind::UvLock | LockfileKind::PoetryLock | LockfileKind::RequirementsTxt => {
                Ecosystem::Pypi
            }
            LockfileKind::GradleLockfile | LockfileKind::VersionsToml => Ecosystem::Gradle,
            LockfileKind::PackageResolved => Ecosystem::SwiftPm,
        }
    }
}

/*
Purpose: Parses one lockfile; `lockfile` is the path recorded on every package. It belongs to the
deps module, which resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access. It sits in the domain layer, which holds pure types and
rules and performs no I/O.

Business Rules Applied:
- `parse_lockfile` keeps the deps module rules in one place so every caller applies them the same
  way
- `parse_lockfile` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps: None. `parse_lockfile` relies on types that are already validated.

Domain Errors:
- `EngineError` propagated from a fallible call inside the body with the `?` operator

Parameters:
- `kind` - the kind of type `LockfileKind`, taken by value
- `lockfile` - the lockfile of type `&str`, borrowed for the duration of the call
- `text` - the text of type `&str`, borrowed for the duration of the call

Returns: `Result<Vec<LockedPackage>, EngineError>`, carrying `Vec<LockedPackage>` on success or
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
pub fn parse_lockfile(
    kind: LockfileKind,
    lockfile: &str,
    text: &str,
) -> Result<Vec<LockedPackage>, EngineError> {
    let pairs = match kind {
        LockfileKind::CargoLock => toml_packages(text, |p| p.get("source").is_some()),
        LockfileKind::UvLock => toml_packages(text, |p| {
            !p.get("source")
                .is_some_and(|s| s.contains("editable") || s.contains("virtual"))
        }),
        LockfileKind::PoetryLock => toml_packages(text, |_| true),
        LockfileKind::PackageLockJson => return package_lock(text, lockfile),
        LockfileKind::PnpmLockYaml => pnpm_lock(text),
        LockfileKind::RequirementsTxt => requirements(text),
        LockfileKind::GradleLockfile => gradle_lockfile(text),
        LockfileKind::VersionsToml => versions_catalog(text),
        LockfileKind::PackageResolved => package_resolved(text)?,
    };
    let mut out: Vec<LockedPackage> = pairs
        .into_iter()
        .map(|(name, version)| LockedPackage {
            ecosystem: kind.ecosystem(),
            name,
            version,
            lockfile: lockfile.to_string(),
            location: None,
        })
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

/*
Purpose: The function `unsupported` computes the unsupported result from its arguments. It belongs
to the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the domain layer, which holds pure
types and rules and performs no I/O.

Business Rules Applied:
- `unsupported` keeps the deps module rules in one place so every caller applies them the same way
- `unsupported` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps: None. `unsupported` relies on types that are already validated.

Domain Errors: None. `unsupported` is infallible and returns no `Result`.

Parameters:
- `what` - the what of type `&str`, borrowed for the duration of the call
- `detail` - the detail of type `impl std::fmt::Display`, accepted generically through `impl Trait`

Returns: `EngineError`, owned by the caller. The caller owns the returned value and may keep it
after `unsupported` ends.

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
fn unsupported(what: &str, detail: impl std::fmt::Display) -> EngineError {
    EngineError::new(ErrorCode::LockfileUnsupported, format!("{what}: {detail}"))
}

/*
Purpose: The function `unquote` computes the unquote result from its arguments. It belongs to the
deps module, which resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access. It sits in the domain layer, which holds pure types and
rules and performs no I/O.

Business Rules Applied:
- `unquote` keeps the deps module rules in one place so every caller applies them the same way
- `unquote` stays deterministic for the same inputs so repeated agent requests give the same answer

Validation Steps: None. `unquote` relies on types that are already validated.

Domain Errors: None. `unquote` is infallible and returns no `Result`.

Parameters:
- `value` - the value of type `&str`, borrowed for the duration of the call

Returns: `&str`, a borrow tied to the receiver.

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
fn unquote(value: &str) -> &str {
    let v = value.trim();
    v.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| v.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .unwrap_or(v)
}

/*
Purpose: `((package))` tables with `name = "..."` and `version = "..."` (Cargo.lock, uv.lock,
poetry.lock). `keep` sees the table's raw keys. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Business Rules Applied:
- `toml_packages` keeps the deps module rules in one place so every caller applies them the same way
- `toml_packages` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `line.starts_with('[')` and take the early branch when it holds.
2. Check `line == "[[package]]"` and take the early branch when it holds.
3. Check `!key.is_empty() && !table.contains_key(key)` and take the early branch when it holds.

Domain Errors: None. `toml_packages` is infallible and returns no `Result`.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call
- `keep` - the keep of type `impl Fn(&std::collections::HashMap<String, String>) -> bool,`, accepted
  generically through `impl Trait`

Returns: `Vec<(String, String)>`, owned by the caller.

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
fn toml_packages(
    text: &str,
    keep: impl Fn(&std::collections::HashMap<String, String>) -> bool,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut current: Option<std::collections::HashMap<String, String>> = None;
    let flush = |table: Option<std::collections::HashMap<String, String>>,
                 out: &mut Vec<(String, String)>| {
        if let Some(table) = table
            && let (Some(name), Some(version)) = (table.get("name"), table.get("version"))
            && keep(&table)
        {
            out.push((name.clone(), version.clone()));
        }
    };
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            let previous = current.take();
            flush(previous, &mut out);
            if line == "[[package]]" {
                current = Some(std::collections::HashMap::new());
            }
            continue;
        }
        if let (Some(table), Some((key, value))) = (current.as_mut(), line.split_once('=')) {
            let key = key.trim();
            if !key.is_empty() && !table.contains_key(key) {
                table.insert(key.to_string(), unquote(value).to_string());
            }
        }
    }
    flush(current, &mut out);
    out
}

/*
Purpose: The function `package_lock` computes the package lock result from its arguments. It belongs
to the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the domain layer, which holds pure
types and rules and performs no I/O.

Business Rules Applied:
- `package_lock` keeps the deps module rules in one place so every caller applies them the same way
- `package_lock` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `let Some(packages) = doc.get("packages").and_then(Json::as_object)` and take the early
  branch when it holds.
2. Check `entry.get("link").and_then(Json::as_bool) == Some(true)` and take the early branch when it
  holds.
3. Check `let Some(deps) = doc.get("dependencies")` and take the early branch when it holds.
4. Check `let Some(version) = entry.get("version").and_then(Json::as_str)` and take the early branch
  when it holds.

Domain Errors:
- `EngineError` propagated from a fallible call inside the body with the `?` operator

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call
- `lockfile` - the lockfile of type `&str`, borrowed for the duration of the call

Returns: `Result<Vec<LockedPackage>, EngineError>`, carrying `Vec<LockedPackage>` on success or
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
fn package_lock(text: &str, lockfile: &str) -> Result<Vec<LockedPackage>, EngineError> {
    let doc = Json::parse(text).map_err(|e| unsupported("package-lock.json", e))?;
    let mut out = Vec::new();
    if let Some(packages) = doc.get("packages").and_then(Json::as_object) {
        for (key, entry) in packages {
            let Some(at) = key.rfind("node_modules/") else {
                continue;
            };
            if entry.get("link").and_then(Json::as_bool) == Some(true) {
                continue;
            }
            let Some(version) = entry.get("version").and_then(Json::as_str) else {
                continue;
            };
            out.push(LockedPackage {
                ecosystem: Ecosystem::Npm,
                name: key[at + "node_modules/".len()..].to_string(),
                version: version.to_string(),
                lockfile: lockfile.to_string(),
                location: Some(key.clone()),
            });
        }
    } else if let Some(deps) = doc.get("dependencies") {
        // lockfileVersion 1: nested `dependencies` maps.
        let mut stack: Vec<(String, &Json)> = vec![("node_modules".to_string(), deps)];
        while let Some((prefix, deps)) = stack.pop() {
            for (name, entry) in deps.as_object().unwrap_or(&[]) {
                let location = format!("{prefix}/{name}");
                if let Some(version) = entry.get("version").and_then(Json::as_str) {
                    out.push(LockedPackage {
                        ecosystem: Ecosystem::Npm,
                        name: name.clone(),
                        version: version.to_string(),
                        lockfile: lockfile.to_string(),
                        location: Some(location.clone()),
                    });
                }
                if let Some(nested) = entry.get("dependencies") {
                    stack.push((format!("{location}/node_modules"), nested));
                }
            }
        }
    } else {
        return Err(unsupported(
            "package-lock.json",
            "no `packages` or `dependencies` map",
        ));
    }
    out.sort();
    Ok(out)
}

/*
Purpose: Keys of the top-level `packages:` map - `/name@1.0.0`, `name@1.0.0(peer@2)`,
`'@scope/name@1.0.0'` (v6–v9) or `/name/1.0.0` (v5). It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Business Rules Applied:
- `pnpm_lock` keeps the deps module rules in one place so every caller applies them the same way
- `pnpm_lock` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `!line.starts_with(' ') && !line.trim().is_empty()` and take the early branch when it
  holds.
2. Check `!in_packages || !line.starts_with("  ") || line.starts_with("   ")` and take the early
  branch when it holds.
3. Check `let Some((name, version)) = parsed` and take the early branch when it holds.
4. Check `!name.is_empty() && !version.is_empty()` and take the early branch when it holds.

Domain Errors: None. `pnpm_lock` is infallible and returns no `Result`.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Returns: `Vec<(String, String)>`, owned by the caller.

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
fn pnpm_lock(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut in_packages = false;
    for line in text.lines() {
        if !line.starts_with(' ') && !line.trim().is_empty() {
            in_packages = line.trim_end() == "packages:";
            continue;
        }
        if !in_packages || !line.starts_with("  ") || line.starts_with("   ") {
            continue;
        }
        let Some(key) = line.trim().strip_suffix(':') else {
            continue;
        };
        let key = unquote(key).trim_start_matches('/');
        let key = key.split('(').next().unwrap_or(key);
        // Package names hold no `@` past a scope prefix, so the first later `@` starts the version.
        let parsed = match key[1.min(key.len())..].find('@') {
            Some(at) => Some((&key[..at + 1], &key[at + 2..])),
            None => key.rsplit_once('/'),
        };
        if let Some((name, version)) = parsed {
            let version = version.split('_').next().unwrap_or(version);
            if !name.is_empty() && !version.is_empty() {
                out.push((name.to_string(), version.to_string()));
            }
        }
    }
    out
}

/*
Purpose: Only `name==version` pins are lockfile-exact. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Business Rules Applied:
- `requirements` keeps the deps module rules in one place so every caller applies them the same way
- `requirements` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `line.starts_with('-')` and take the early branch when it holds.

Domain Errors: None. `requirements` is infallible and returns no `Result`.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Returns: `Vec<(String, String)>`, owned by the caller.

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
fn requirements(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let line = line.split('#').next()?.split(';').next()?.trim();
            if line.starts_with('-') {
                return None;
            }
            let (name, version) = line.split_once("==")?;
            let name = name.split('[').next()?.trim();
            let version = version.split(',').next()?.trim();
            (!name.is_empty() && !version.is_empty() && !version.contains('*'))
                .then(|| (name.to_string(), version.to_string()))
        })
        .collect()
}

/*
Purpose: `group:artifact:version=classpaths` lines. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the domain layer, which holds pure types and rules and performs no I/O.
The caller supplies `text` and receives `Vec<(String, String)>` in return.

Business Rules Applied:
- `gradle_lockfile` keeps the deps module rules in one place so every caller applies them the same
  way
- `gradle_lockfile` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `line.starts_with('#') || line.starts_with("empty=")` and take the early branch when it
  holds.

Domain Errors: None. `gradle_lockfile` is infallible and returns no `Result`.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Returns: `Vec<(String, String)>`, owned by the caller.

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
fn gradle_lockfile(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.starts_with('#') || line.starts_with("empty=") {
                return None;
            }
            let coords = line.split('=').next()?;
            let mut parts = coords.split(':');
            let (group, artifact, version) = (parts.next()?, parts.next()?, parts.next()?);
            Some((format!("{group}:{artifact}"), version.to_string()))
        })
        .collect()
}

/*
Purpose: `(versions)` plus `(libraries)` entries of a Gradle version catalog. It belongs to the deps
module, which resolves lockfile-exact dependency versions and serves their documentation from local
package caches without network access. It sits in the domain layer, which holds pure types and rules
and performs no I/O.

Business Rules Applied:
- `versions_catalog` keeps the deps module rules in one place so every caller applies them the same
  way
- `versions_catalog` stays deterministic for the same inputs so repeated agent requests give the
  same answer

Validation Steps:
1. Check `line.starts_with('[')` and take the early branch when it holds.
2. Check `value.starts_with('` and take the early branch when it holds.
3. Check `let Some(version) = version` and take the early branch when it holds.
4. Check `!value.starts_with('` and take the early branch when it holds.

Domain Errors: None. `versions_catalog` is infallible and returns no `Result`.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Returns: `Vec<(String, String)>`, owned by the caller.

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
fn versions_catalog(text: &str) -> Vec<(String, String)> {
    let mut versions = std::collections::HashMap::new();
    let mut libraries: Vec<String> = Vec::new();
    let mut section = "";
    for line in text.lines() {
        let line = line.split(" #").next().unwrap_or(line).trim();
        if line.starts_with('[') {
            section = line.trim_matches(|c| c == '[' || c == ']');
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match section {
            "versions" => {
                let value = value.trim();
                let version = if value.starts_with('{') {
                    inline_field(value, "strictly").or_else(|| inline_field(value, "require"))
                } else {
                    Some(unquote(value).to_string())
                };
                if let Some(version) = version {
                    versions.insert(key.trim().to_string(), version);
                }
            }
            "libraries" => libraries.push(value.trim().to_string()),
            _ => {}
        }
    }
    libraries
        .into_iter()
        .filter_map(|value| {
            if !value.starts_with('{') {
                let coords = unquote(&value);
                let mut parts = coords.split(':');
                let (g, a, v) = (parts.next()?, parts.next()?, parts.next()?);
                return Some((format!("{g}:{a}"), v.to_string()));
            }
            let module = inline_field(&value, "module").or_else(|| {
                Some(format!(
                    "{}:{}",
                    inline_field(&value, "group")?,
                    inline_field(&value, "name")?
                ))
            })?;
            let version = inline_field(&value, "version.ref")
                .or_else(|| inline_field(&value, "ref"))
                .and_then(|r| versions.get(&r).cloned())
                .or_else(|| inline_field(&value, "version"))?;
            Some((module, version))
        })
        .collect()
}

/*
Purpose: Reads `key = "value"` from an inline TOML table. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. It sits in the domain layer, which holds pure types and rules and performs
no I/O.

Business Rules Applied:
- `inline_field` keeps the deps module rules in one place so every caller applies them the same way
- `inline_field` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps: None. `inline_field` relies on types that are already validated.

Domain Errors: None. `inline_field` is infallible and returns no `Result`.

Parameters:
- `table` - the table of type `&str`, borrowed for the duration of the call
- `key` - the key of type `&str`, borrowed for the duration of the call

Returns: `Option<String>`, which is `None` when there is nothing to return.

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
fn inline_field(table: &str, key: &str) -> Option<String> {
    let mut rest = table;
    while let Some(at) = rest.find(key) {
        let before = rest[..at].chars().last();
        let after = rest[at + key.len()..].trim_start();
        let boundary = before.is_none_or(|c| c == '{' || c == ',' || c.is_whitespace());
        if boundary
            && let Some(value) = after.strip_prefix('=')
            && let Some(stripped) = value.trim_start().strip_prefix('"')
        {
            return stripped.split('"').next().map(str::to_string);
        }
        rest = &rest[at + key.len()..];
    }
    None
}

/*
Purpose: The function `package_resolved` computes the package resolved result from its arguments. It
belongs to the deps module, which resolves lockfile-exact dependency versions and serves their
documentation from local package caches without network access. It sits in the domain layer, which
holds pure types and rules and performs no I/O.

Business Rules Applied:
- `package_resolved` keeps the deps module rules in one place so every caller applies them the same
  way
- `package_resolved` stays deterministic for the same inputs so repeated agent requests give the
  same answer

Validation Steps: None. `package_resolved` relies on types that are already validated.

Domain Errors:
- `EngineError` propagated from a fallible call inside the body with the `?` operator

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Returns: `Result<Vec<(String, String)>, EngineError>`, carrying `Vec<(String, String)>` on success
or `EngineError` when the operation is refused.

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
fn package_resolved(text: &str) -> Result<Vec<(String, String)>, EngineError> {
    let doc = Json::parse(text).map_err(|e| unsupported("Package.resolved", e))?;
    let pins = doc
        .get("pins")
        .or_else(|| doc.get("object").and_then(|o| o.get("pins")))
        .and_then(Json::as_array)
        .ok_or_else(|| unsupported("Package.resolved", "no `pins` array"))?;
    Ok(pins
        .iter()
        .filter_map(|pin| {
            let name = pin
                .get("identity")
                .or_else(|| pin.get("package"))
                .and_then(Json::as_str)?;
            let state = pin.get("state")?;
            let version = state
                .get("version")
                .and_then(Json::as_str)
                .map(str::to_string)
                .or_else(|| {
                    state
                        .get("revision")
                        .and_then(Json::as_str)
                        .map(|r| r.chars().take(12).collect())
                })?;
            Some((name.to_string(), version))
        })
        .collect())
}

/*
Module Title: Deps Domain Tests

Module Description: The `tests` module holds `names`, `pair`, `cargo_lock_skips_workspace_members`,
`package_lock_v3_and_v1`, `pnpm_lock_v5_v6_and_v9_keys`, `uv_poetry_and_requirements`. It belongs to
the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access.

Domain Responsibility:
- `tests` gathers the tests items of the deps domain crate under one path
- `tests` keeps each tests item in its own file so every item has one home

Key Aggregates:
- `names` - the names item
- `pair` - the pair item
- `cargo_lock_skips_workspace_members` - the cargo lock skips workspace members item
- `package_lock_v3_and_v1` - the package lock v3 and v1 item
- `pnpm_lock_v5_v6_and_v9_keys` - the pnpm lock v5 v6 and v9 keys item
- `uv_poetry_and_requirements` - the uv poetry and requirements item
- `gradle_lockfile_and_version_catalog` - the gradle lockfile and version catalog item
- `package_resolved_v1_and_v2` - the package resolved v1 and v2 item

Business Rules:
- items under `tests` depend only on the layers below the domain layer
- each file under `tests` holds one primary item named after the file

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
#[cfg(test)]
mod tests {
    use super::*;

    /*
    Purpose: Test `names` checks that names. It belongs to the deps module, which resolves
    lockfile-exact dependency versions and serves their documentation from local package caches
    without network access. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Business Rules Applied:
    - `names` keeps the deps module rules in one place so every caller applies them the same way
    - `names` stays deterministic for the same inputs so repeated agent requests give the same
      answer

    Validation Steps: None. `names` relies on types that are already validated.

    Domain Errors: None. `names` is infallible and returns no `Result`.

    Parameters:
    - `kind` - the kind of type `LockfileKind`, taken by value
    - `text` - the text of type `&str`, borrowed for the duration of the call

    Returns: `Vec<(String, String)>`, owned by the caller.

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
    fn names(kind: LockfileKind, text: &str) -> Vec<(String, String)> {
        parse_lockfile(kind, kind.path(), text)
            .unwrap()
            .into_iter()
            .map(|p| (p.name, p.version))
            .collect()
    }

    /*
    Purpose: Test `pair` checks that pair. It belongs to the deps module, which resolves
    lockfile-exact dependency versions and serves their documentation from local package caches
    without network access. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Business Rules Applied:
    - `pair` keeps the deps module rules in one place so every caller applies them the same way
    - `pair` stays deterministic for the same inputs so repeated agent requests give the same answer

    Validation Steps: None. `pair` relies on types that are already validated.

    Domain Errors: None. `pair` is infallible and returns no `Result`.

    Parameters:
    - `n` - the n of type `&str`, borrowed for the duration of the call
    - `v` - the v of type `&str`, borrowed for the duration of the call

    Returns: `(String, String)`, owned by the caller.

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
    fn pair(n: &str, v: &str) -> (String, String) {
        (n.to_string(), v.to_string())
    }

    /*
    Purpose: Test `cargo_lock_skips_workspace_members` checks that cargo lock skips workspace
    members. It belongs to the deps module, which resolves lockfile-exact dependency versions and
    serves their documentation from local package caches without network access. It sits in the
    domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `cargo_lock_skips_workspace_members` keeps the deps module rules in one place so every caller
      applies them the same way
    - `cargo_lock_skips_workspace_members` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps: None. `cargo_lock_skips_workspace_members` relies on types that are already
    validated.

    Domain Errors: None. `cargo_lock_skips_workspace_members` is infallible and returns no `Result`.

    Parameters: None. `cargo_lock_skips_workspace_members` takes no arguments.

    Returns: None. `cargo_lock_skips_workspace_members` returns unit and reports its outcome through
    its side effects.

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
    #[test]
    fn cargo_lock_skips_workspace_members() {
        let text = "version = 4\n\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\ndependencies = [\"serde\"]\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.219\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"abc\"\n";
        assert_eq!(
            names(LockfileKind::CargoLock, text),
            vec![pair("serde", "1.0.219")]
        );
    }

    /*
    Purpose: Test `package_lock_v3_and_v1` checks that package lock v3 and v1. It belongs to the
    deps module, which resolves lockfile-exact dependency versions and serves their documentation
    from local package caches without network access. It sits in the domain layer, which holds pure
    types and rules and performs no I/O.

    Business Rules Applied:
    - `package_lock_v3_and_v1` keeps the deps module rules in one place so every caller applies them
      the same way
    - `package_lock_v3_and_v1` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Validation Steps: None. `package_lock_v3_and_v1` relies on types that are already validated.

    Domain Errors: None. `package_lock_v3_and_v1` is infallible and returns no `Result`.

    Parameters: None. `package_lock_v3_and_v1` takes no arguments.

    Returns: None. `package_lock_v3_and_v1` returns unit and reports its outcome through its side
    effects.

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
    #[test]
    fn package_lock_v3_and_v1() {
        let v3 = r#"{"lockfileVersion":3,"packages":{"":{"name":"app"},"node_modules/zod":{"version":"3.23.8"},"node_modules/a/node_modules/@types/node":{"version":"20.1.0"},"node_modules/local":{"link":true}}}"#;
        let pkgs = parse_lockfile(LockfileKind::PackageLockJson, "package-lock.json", v3).unwrap();
        assert_eq!(pkgs.len(), 2);
        let types = pkgs.iter().find(|p| p.name == "@types/node").unwrap();
        assert_eq!(
            types.location.as_deref(),
            Some("node_modules/a/node_modules/@types/node")
        );
        let v1 = r#"{"lockfileVersion":1,"dependencies":{"left-pad":{"version":"1.3.0","dependencies":{"x":{"version":"0.0.1"}}}}}"#;
        assert_eq!(
            names(LockfileKind::PackageLockJson, v1),
            vec![pair("left-pad", "1.3.0"), pair("x", "0.0.1")]
        );
        assert_eq!(
            parse_lockfile(LockfileKind::PackageLockJson, "p", "{}")
                .unwrap_err()
                .code,
            ErrorCode::LockfileUnsupported
        );
    }

    /*
    Purpose: Test `pnpm_lock_v5_v6_and_v9_keys` checks that pnpm lock v5 v6 and v9 keys. It belongs
    to the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the domain layer,
    which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `pnpm_lock_v5_v6_and_v9_keys` keeps the deps module rules in one place so every caller applies
      them the same way
    - `pnpm_lock_v5_v6_and_v9_keys` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps: None. `pnpm_lock_v5_v6_and_v9_keys` relies on types that are already
    validated.

    Domain Errors: None. `pnpm_lock_v5_v6_and_v9_keys` is infallible and returns no `Result`.

    Parameters: None. `pnpm_lock_v5_v6_and_v9_keys` takes no arguments.

    Returns: None. `pnpm_lock_v5_v6_and_v9_keys` returns unit and reports its outcome through its
    side effects.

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
    #[test]
    fn pnpm_lock_v5_v6_and_v9_keys() {
        let text = "lockfileVersion: '9.0'\n\nimporters:\n  .:\n    dependencies:\n      zod:\n        specifier: ^3\n\npackages:\n  zod@3.23.8:\n    resolution: {integrity: x}\n  '@types/node@20.11.0':\n    resolution: {integrity: y}\n  /lodash@4.17.21:\n    resolution: {integrity: z}\n  /react-dom@18.2.0(react@18.2.0):\n    dev: false\n  /styled@5.3.0_react@18.2.0:\n    dev: false\n  /left-pad/1.3.0:\n    dev: true\n\nsnapshots:\n  zod@3.23.8: {}\n";
        assert_eq!(
            names(LockfileKind::PnpmLockYaml, text),
            vec![
                pair("@types/node", "20.11.0"),
                pair("left-pad", "1.3.0"),
                pair("lodash", "4.17.21"),
                pair("react-dom", "18.2.0"),
                pair("styled", "5.3.0"),
                pair("zod", "3.23.8"),
            ]
        );
    }

    /*
    Purpose: Test `uv_poetry_and_requirements` checks that uv poetry and requirements. It belongs to
    the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the domain layer,
    which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `uv_poetry_and_requirements` keeps the deps module rules in one place so every caller applies
      them the same way
    - `uv_poetry_and_requirements` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps: None. `uv_poetry_and_requirements` relies on types that are already validated.

    Domain Errors: None. `uv_poetry_and_requirements` is infallible and returns no `Result`.

    Parameters: None. `uv_poetry_and_requirements` takes no arguments.

    Returns: None. `uv_poetry_and_requirements` returns unit and reports its outcome through its
    side effects.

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
    #[test]
    fn uv_poetry_and_requirements() {
        let uv = "version = 1\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\nsource = { editable = \".\" }\n\n[[package]]\nname = \"httpx\"\nversion = \"0.27.0\"\nsource = { registry = \"https://pypi.org/simple\" }\n";
        assert_eq!(
            names(LockfileKind::UvLock, uv),
            vec![pair("httpx", "0.27.0")]
        );
        let poetry = "[[package]]\nname = \"requests\"\nversion = \"2.32.3\"\ndescription = \"x\"\n\n[package.dependencies]\nidna = \">=2.5\"\n\n[metadata]\nlock-version = \"2.0\"\n";
        assert_eq!(
            names(LockfileKind::PoetryLock, poetry),
            vec![pair("requests", "2.32.3")]
        );
        let req = "# pinned\nrequests[socks]==2.32.3 ; python_version >= '3.8'\n-r base.txt\nflask>=2\nPyYAML==6.0.1  # yaml\n";
        assert_eq!(
            names(LockfileKind::RequirementsTxt, req),
            vec![pair("PyYAML", "6.0.1"), pair("requests", "2.32.3")]
        );
    }

    /*
    Purpose: Test `gradle_lockfile_and_version_catalog` checks that gradle lockfile and version
    catalog. It belongs to the deps module, which resolves lockfile-exact dependency versions and
    serves their documentation from local package caches without network access. It sits in the
    domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `gradle_lockfile_and_version_catalog` keeps the deps module rules in one place so every caller
      applies them the same way
    - `gradle_lockfile_and_version_catalog` stays deterministic for the same inputs so repeated
      agent requests give the same answer

    Validation Steps: None. `gradle_lockfile_and_version_catalog` relies on types that are already
    validated.

    Domain Errors: None. `gradle_lockfile_and_version_catalog` is infallible and returns no
    `Result`.

    Parameters: None. `gradle_lockfile_and_version_catalog` takes no arguments.

    Returns: None. `gradle_lockfile_and_version_catalog` returns unit and reports its outcome
    through its side effects.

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
    #[test]
    fn gradle_lockfile_and_version_catalog() {
        let lock = "# This is a Gradle generated file\ncom.squareup.okio:okio:3.9.0=compileClasspath,runtimeClasspath\nempty=annotationProcessor\n";
        assert_eq!(
            names(LockfileKind::GradleLockfile, lock),
            vec![pair("com.squareup.okio:okio", "3.9.0")]
        );
        let catalog = "[versions]\nkotlin = \"2.0.0\"\nktor = { strictly = \"2.3.12\" }\n\n[libraries]\ncoroutines = { module = \"org.jetbrains.kotlinx:kotlinx-coroutines-core\", version = \"1.8.1\" }\nktor-core = { group = \"io.ktor\", name = \"ktor-client-core\", version.ref = \"ktor\" }\nstdlib = \"org.jetbrains.kotlin:kotlin-stdlib:2.0.0\"\n\n[plugins]\nandroid = { id = \"com.android.application\", version = \"8.5.0\" }\n";
        assert_eq!(
            names(LockfileKind::VersionsToml, catalog),
            vec![
                pair("io.ktor:ktor-client-core", "2.3.12"),
                pair("org.jetbrains.kotlin:kotlin-stdlib", "2.0.0"),
                pair("org.jetbrains.kotlinx:kotlinx-coroutines-core", "1.8.1"),
            ]
        );
    }

    /*
    Purpose: Test `package_resolved_v1_and_v2` checks that package resolved v1 and v2. It belongs to
    the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the domain layer,
    which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `package_resolved_v1_and_v2` keeps the deps module rules in one place so every caller applies
      them the same way
    - `package_resolved_v1_and_v2` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps: None. `package_resolved_v1_and_v2` relies on types that are already validated.

    Domain Errors: None. `package_resolved_v1_and_v2` is infallible and returns no `Result`.

    Parameters: None. `package_resolved_v1_and_v2` takes no arguments.

    Returns: None. `package_resolved_v1_and_v2` returns unit and reports its outcome through its
    side effects.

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
    #[test]
    fn package_resolved_v1_and_v2() {
        let v2 = r#"{"pins":[{"identity":"swift-log","kind":"remoteSourceControl","location":"https://github.com/apple/swift-log.git","state":{"revision":"abc","version":"1.5.4"}},{"identity":"branchy","state":{"branch":"main","revision":"0123456789abcdef"}}],"version":2}"#;
        assert_eq!(
            names(LockfileKind::PackageResolved, v2),
            vec![pair("branchy", "0123456789ab"), pair("swift-log", "1.5.4")]
        );
        let v1 = r#"{"object":{"pins":[{"package":"Alamofire","repositoryURL":"u","state":{"version":"5.9.1"}}]},"version":1}"#;
        assert_eq!(
            names(LockfileKind::PackageResolved, v1),
            vec![pair("Alamofire", "5.9.1")]
        );
    }
}
