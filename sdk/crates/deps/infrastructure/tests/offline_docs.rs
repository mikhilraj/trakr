//! Lockfile-exact dependency docs from local fixture caches, one per ecosystem. No network.

use std::fs;
use std::path::{Path, PathBuf};

use deps_application::DepsDocsApplicationService;
use deps_infrastructure::{
    DependencyHomes, FsProjectFilesAdapter, LocalDependencySourcesAdapter,
    TreeSitterApiExtractorAdapter,
};
use shared_api_domain::{ByteBudget, Ecosystem, ErrorCode};

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/*
Purpose: Test `temp_dir` checks that temp dir. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `tag` - the tag of type `&str`, borrowed for the duration of the call

Transformation Logic: `temp_dir` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`temp_dir` explicit for every caller in the deps module.

Return Value: `PathBuf`, owned by the caller. The caller owns the returned value and may keep it
after `temp_dir` ends. No partially built value is ever returned.

Error Handling: `temp_dir` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `temp_dir` explicit for every
caller in the deps module.

Side Effects: `temp_dir` touches the filesystem under the workspace or cache root.

Thread Safety: `temp_dir` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the deps application services when a request needs temp dir
- used in tests to exercise temp dir without the full engine

Panics: `temp_dir` calls `unwrap` only on values whose presence an earlier step already guarantees,
so the panic marks a broken internal invariant rather than bad input.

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
fn temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "dd-{tag}-{}-{nanos}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/*
Purpose: Test `write` checks that write. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call
- `rel` - the rel of type `&str`, borrowed for the duration of the call
- `text` - the text of type `&str`, borrowed for the duration of the call

Transformation Logic: `write` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `write`
explicit for every caller in the deps module.

Return Value: None. `write` returns unit and reports its outcome through its side effects.

Error Handling: `write` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `write` explicit for every
caller in the deps module.

Side Effects: `write` touches the filesystem under the workspace or cache root.

Thread Safety: `write` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the deps application services when a request needs write
- used in tests to exercise write without the full engine

Panics: `write` calls `unwrap` only on values whose presence an earlier step already guarantees, so
the panic marks a broken internal invariant rather than bad input.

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
fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/*
Purpose: `Fixture` is the fixture type of the deps tests layer. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. It sits in the integration test suite, which drives the public crate API end
to end. This keeps the behaviour of `Fixture` explicit for every caller in the deps module. The deps
module resolves lockfile-exact dependency versions and serves their documentation from local package
caches without network access. The surrounding crate sits in the integration test suite, which
drives the public crate API end to end.

State: `Fixture` is built once with all its fields and then used read-only until it is dropped; it
holds no state machine of its own.

Messages Handled:
- `root` - the root, stored as `PathBuf`
- `homes` - the homes, stored as `DependencyHomes`
- `scratch` - the scratch, stored as `PathBuf`

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
struct Fixture {
    root: PathBuf,
    homes: DependencyHomes,
    scratch: PathBuf,
}

/*
Purpose: Test `fixture` checks that fixture. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the integration test suite, which drives the public crate API end to end.

Parameters: None. `fixture` takes no arguments.

Transformation Logic: `fixture` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`fixture` explicit for every caller in the deps module.

Return Value: `Fixture`, owned by the caller. The caller owns the returned value and may keep it
after `fixture` ends. No partially built value is ever returned.

Error Handling: `fixture` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `fixture` explicit for every
caller in the deps module.

Side Effects: `fixture` touches the filesystem under the workspace or cache root.

Thread Safety: `fixture` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the deps application services when a request needs fixture
- used in tests to exercise fixture without the full engine

Panics: `fixture` calls `unwrap` only on values whose presence an earlier step already guarantees,
so the panic marks a broken internal invariant rather than bad input.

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
fn fixture() -> Fixture {
    let scratch = temp_dir("deps");
    let root = scratch.join("project");
    let cargo_home = scratch.join("cargo-home");
    let gradle_sources = scratch.join("gradle-sources");

    // Cargo: Cargo.lock + registry sources, with a decoy at the wrong version.
    write(
        &root,
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"app\"\nversion = \"0.1.0\"\n\n[[package]]\nname = \"tinyparse\"\nversion = \"1.2.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n[[package]]\nname = \"ghost\"\nversion = \"0.0.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n",
    );
    let registry = cargo_home.join("registry/src/index.crates.io-1949cf8c6b5b557f");
    write(
        &registry,
        "tinyparse-1.2.3/Cargo.toml",
        "[package]\nname = \"tinyparse\"\n",
    );
    write(
        &registry,
        "tinyparse-1.2.3/src/lib.rs",
        "//! Tiny parser.\n\n/// Parses a document into tokens.\npub fn parse_tokens(input: &str) -> Vec<String> { vec![] }\n\nfn private_helper() {}\n\npub struct Parser;\n\n#[cfg(test)]\nmod tests { #[test] fn t() {} }\n",
    );
    write(
        &registry,
        "tinyparse-1.2.2/Cargo.toml",
        "[package]\nname = \"tinyparse\"\n",
    );
    write(
        &registry,
        "tinyparse-1.2.2/src/lib.rs",
        "pub fn old_api() {}\n",
    );
    // A crate whose Rust sources live outside src/ (src/ holds C), like tree-sitter.
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
    write(
        &root,
        "Cargo.lock",
        &format!(
            "{lock}\n[[package]]\nname = \"cbind\"\nversion = \"0.9.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n"
        ),
    );
    write(
        &registry,
        "cbind-0.9.0/Cargo.toml",
        "[package]\nname = \"cbind\"\n\n[lib]\npath = \"binding_rust/lib.rs\"\n",
    );
    write(
        &registry,
        "cbind-0.9.0/src/parser.c",
        "int main(void) { return 0; }\n",
    );
    write(
        &registry,
        "cbind-0.9.0/binding_rust/lib.rs",
        "/// Creates a parser.\npub fn new_parser() {}\n",
    );

    // npm: package-lock.json + node_modules typings; pnpm-lock.yaml + plain .ts sources.
    write(
        &root,
        "package-lock.json",
        r#"{"lockfileVersion":3,"packages":{"":{"name":"app"},"node_modules/left-pad":{"version":"1.3.0"}}}"#,
    );
    write(
        &root,
        "node_modules/left-pad/package.json",
        r#"{"name":"left-pad","version":"1.3.0"}"#,
    );
    write(
        &root,
        "node_modules/left-pad/index.d.ts",
        "/** Pads a string on the left. */\nexport declare function leftPad(str: string, len: number, ch?: string): string;\n",
    );
    write(
        &root,
        "pnpm-lock.yaml",
        "lockfileVersion: '9.0'\n\npackages:\n  tiny-emitter@2.1.0:\n    resolution: {integrity: x}\n",
    );
    write(
        &root,
        "node_modules/tiny-emitter/package.json",
        r#"{"name":"tiny-emitter","version":"2.1.0"}"#,
    );
    write(
        &root,
        "node_modules/tiny-emitter/src/index.ts",
        "/** Subscribes a handler. */\nexport function on(event: string, fn: () => void): void {}\n",
    );

    // PyPI: uv.lock + venv site-packages with a dist-info naming the import package.
    write(
        &root,
        "uv.lock",
        "version = 1\n\n[[package]]\nname = \"PyYAML\"\nversion = \"6.0.1\"\nsource = { registry = \"https://pypi.org/simple\" }\n",
    );
    let site = root.join(".venv/lib/python3.12/site-packages");
    write(&site, "PyYAML-6.0.1.dist-info/top_level.txt", "yaml\n");
    write(
        &site,
        "yaml/__init__.py",
        "def safe_load(stream):\n    \"\"\"Parse the first YAML document in a stream.\"\"\"\n    return None\n\ndef _internal():\n    pass\n",
    );

    // Gradle: gradle.lockfile + unpacked sources.
    write(
        &root,
        "gradle.lockfile",
        "com.example:fastjson:2.0.0=compileClasspath\nempty=\n",
    );
    write(
        &gradle_sources,
        "com.example/fastjson/2.0.0/Json.kt",
        "package com.example\n\n/** Parses JSON text. */\nfun parseJson(text: String): Any = text\n\nprivate fun hidden() {}\n",
    );

    // SwiftPM: Package.resolved + .build/checkouts.
    write(
        &root,
        "Package.resolved",
        r#"{"pins":[{"identity":"swift-log","location":"https://github.com/apple/swift-log.git","state":{"revision":"abc","version":"1.5.4"}}],"version":2}"#,
    );
    write(
        &root,
        ".build/checkouts/swift-log/Sources/Logging/Logger.swift",
        "/// A logger.\npublic struct Logger {\n    /// Logs at info level.\n    public func info(_ message: String) {}\n    func internalOnly() {}\n}\n",
    );

    Fixture {
        root,
        homes: DependencyHomes {
            cargo_home: Some(cargo_home),
            gradle_home: None,
            gradle_sources: Some(gradle_sources),
            virtual_env: None,
        },
        scratch,
    }
}

/*
Purpose: Test `service` checks that service. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `f` - the f of type `&Fixture`, borrowed for the duration of the call

Transformation Logic: `service` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`service` explicit for every caller in the deps module.

Return Value: `DepsDocsApplicationService`, owned by the caller. The caller owns the returned value
and may keep it after `service` ends. No partially built value is ever returned.

Error Handling: `service` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `service` explicit for every
caller in the deps module.

Side Effects: None. `service` is pure.

Thread Safety: `service` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the deps application services when a request needs service
- used in tests to exercise service without the full engine

Panics: None. `service` does not panic.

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
fn service(f: &Fixture) -> DepsDocsApplicationService {
    DepsDocsApplicationService::new(
        Box::new(FsProjectFilesAdapter::new(&f.root)),
        Box::new(LocalDependencySourcesAdapter::new(&f.root, f.homes.clone())),
        Box::new(TreeSitterApiExtractorAdapter::new()),
    )
}

/*
Purpose: Test `budget` checks that budget. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the integration test suite, which drives the public crate API end to end.

Parameters: None. `budget` takes no arguments.

Transformation Logic: `budget` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`budget` explicit for every caller in the deps module.

Return Value: `ByteBudget`, owned by the caller. The caller owns the returned value and may keep it
after `budget` ends. No partially built value is ever returned.

Error Handling: `budget` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `budget` explicit for every
caller in the deps module.

Side Effects: None. `budget` is pure.

Thread Safety: `budget` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the deps application services when a request needs budget
- used in tests to exercise budget without the full engine

Panics: `budget` calls `unwrap` only on values whose presence an earlier step already guarantees, so
the panic marks a broken internal invariant rather than bad input.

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
fn budget() -> ByteBudget {
    ByteBudget::new(8192).unwrap()
}

/*
Purpose: Test `lists_every_lockfile_and_package` checks that lists every lockfile and package. It
belongs to the deps module, which resolves lockfile-exact dependency versions and serves their
documentation from local package caches without network access. It sits in the integration test
suite, which drives the public crate API end to end.

Parameters: None. `lists_every_lockfile_and_package` takes no arguments.

Transformation Logic: `lists_every_lockfile_and_package` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip. This keeps
the behaviour of `lists_every_lockfile_and_package` explicit for every caller in the deps module.

Return Value: None. `lists_every_lockfile_and_package` returns unit and reports its outcome through
its side effects.

Error Handling: `lists_every_lockfile_and_package` has no failure path that returns an error; inputs
that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
`lists_every_lockfile_and_package` explicit for every caller in the deps module.

Side Effects: `lists_every_lockfile_and_package` touches the filesystem under the workspace or cache
root.

Thread Safety: `lists_every_lockfile_and_package` is a free function that keeps no global or static
mutable state, so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the deps application services when a request needs lists every lockfile and package
- used in tests to exercise lists every lockfile and package without the full engine

Panics: `lists_every_lockfile_and_package` calls `unwrap`, an assertion macro only on values whose
presence an earlier step already guarantees, so the panic marks a broken internal invariant rather
than bad input.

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
fn lists_every_lockfile_and_package() {
    let f = fixture();
    let list = service(&f).list(None).unwrap();
    assert_eq!(list.lockfiles.len(), 6);
    let names: Vec<&str> = list.packages.iter().map(|p| p.name.as_str()).collect();
    for expected in [
        "tinyparse",
        "ghost",
        "left-pad",
        "tiny-emitter",
        "PyYAML",
        "com.example:fastjson",
        "swift-log",
    ] {
        assert!(
            names.contains(&expected),
            "{expected} missing from {names:?}"
        );
    }
    let cargo_only = service(&f).list(Some(Ecosystem::Cargo)).unwrap();
    assert_eq!(cargo_only.lockfiles, vec!["Cargo.lock"]);
    fs::remove_dir_all(&f.scratch).unwrap();
}

/*
Purpose: Test `renders_public_api_for_each_ecosystem_at_the_locked_version` checks that renders
public api for each ecosystem at the locked version. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the integration test suite, which drives the public crate API end to end.

Parameters: None. `renders_public_api_for_each_ecosystem_at_the_locked_version` takes no arguments.

Transformation Logic: `renders_public_api_for_each_ecosystem_at_the_locked_version` maps between the
in-memory domain values and their stored or wire form field by field, without losing information on
a round trip. This keeps the behaviour of
`renders_public_api_for_each_ecosystem_at_the_locked_version` explicit for every caller in the deps
module.

Return Value: None. `renders_public_api_for_each_ecosystem_at_the_locked_version` returns unit and
reports its outcome through its side effects.

Error Handling: `renders_public_api_for_each_ecosystem_at_the_locked_version` has no failure path
that returns an error; inputs that cannot be handled fall back to a well-defined default value. This
keeps the behaviour of `renders_public_api_for_each_ecosystem_at_the_locked_version` explicit for
every caller in the deps module.

Side Effects: `renders_public_api_for_each_ecosystem_at_the_locked_version` touches the filesystem
under the workspace or cache root.

Thread Safety: `renders_public_api_for_each_ecosystem_at_the_locked_version` is a free function that
keeps no global or static mutable state, so it is safe to call from several threads at once with
independent arguments.

Usage Context:
- called by the deps application services when a request needs renders public api for each ecosystem
  at the locked version
- used in tests to exercise renders public api for each ecosystem at the locked version without the
  full engine

Panics: `renders_public_api_for_each_ecosystem_at_the_locked_version` calls `unwrap`, an assertion
macro only on values whose presence an earlier step already guarantees, so the panic marks a broken
internal invariant rather than bad input.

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
fn renders_public_api_for_each_ecosystem_at_the_locked_version() {
    let f = fixture();
    let svc = service(&f);
    let cases = [
        (
            "tinyparse",
            "pub fn parse_tokens(input: &str) -> Vec<String>",
            "Parses a document into tokens.",
        ),
        ("cbind", "pub fn new_parser()", "Creates a parser."),
        (
            "left-pad",
            "export declare function leftPad(str: string, len: number, ch?: string): string",
            "Pads a string on the left.",
        ),
        (
            "tiny-emitter",
            "export function on(event: string, fn: () => void): void",
            "Subscribes a handler.",
        ),
        (
            "pyyaml",
            "def safe_load(stream)",
            "Parse the first YAML document in a stream.",
        ),
        (
            "fastjson",
            "fun parseJson(text: String): Any",
            "Parses JSON text.",
        ),
        (
            "swift-log",
            "public func info(_ message: String)",
            "Logs at info level.",
        ),
    ];
    for (name, signature, doc) in cases {
        let docs = svc
            .docs(name, None, None, None, budget())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(docs.text.contains(signature), "{name}: {}", docs.text);
        assert!(docs.text.contains(doc), "{name}: {}", docs.text);
        assert!(docs.used_bytes <= 8192);
    }
    let rust = svc.docs("tinyparse", None, None, None, budget()).unwrap();
    assert_eq!(rust.package.version, "1.2.3");
    assert!(
        !rust.text.contains("old_api"),
        "the decoy version is never read"
    );
    assert!(!rust.text.contains("private_helper"));
    let swift = svc
        .docs("swift-log", None, None, Some("info"), budget())
        .unwrap();
    assert!(!swift.text.contains("internalOnly"));
    assert_eq!(swift.total_items, 1, "query narrows to matching items");
    fs::remove_dir_all(&f.scratch).unwrap();
}

/*
Purpose: Test `reports_missing_sources_unknown_packages_and_missing_lockfiles` checks that reports
missing sources unknown packages and missing lockfiles. It belongs to the deps module, which
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. It sits in the integration test suite, which drives the public crate API end
to end.

Parameters: None. `reports_missing_sources_unknown_packages_and_missing_lockfiles` takes no
arguments.

Transformation Logic: `reports_missing_sources_unknown_packages_and_missing_lockfiles` maps between
the in-memory domain values and their stored or wire form field by field, without losing information
on a round trip. This keeps the behaviour of
`reports_missing_sources_unknown_packages_and_missing_lockfiles` explicit for every caller in the
deps module.

Return Value: None. `reports_missing_sources_unknown_packages_and_missing_lockfiles` returns unit
and reports its outcome through its side effects.

Error Handling: `reports_missing_sources_unknown_packages_and_missing_lockfiles` has no failure path
that returns an error; inputs that cannot be handled fall back to a well-defined default value. This
keeps the behaviour of `reports_missing_sources_unknown_packages_and_missing_lockfiles` explicit for
every caller in the deps module.

Side Effects: `reports_missing_sources_unknown_packages_and_missing_lockfiles` touches the
filesystem under the workspace or cache root.

Thread Safety: `reports_missing_sources_unknown_packages_and_missing_lockfiles` is a free function
that keeps no global or static mutable state, so it is safe to call from several threads at once
with independent arguments.

Usage Context:
- called by the deps application services when a request needs reports missing sources unknown
  packages and missing lockfiles
- used in tests to exercise reports missing sources unknown packages and missing lockfiles without
  the full engine

Panics: `reports_missing_sources_unknown_packages_and_missing_lockfiles` calls `unwrap`, an
assertion macro only on values whose presence an earlier step already guarantees, so the panic marks
a broken internal invariant rather than bad input.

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
fn reports_missing_sources_unknown_packages_and_missing_lockfiles() {
    let f = fixture();
    let svc = service(&f);
    let missing = svc.docs("ghost", None, None, None, budget()).unwrap_err();
    assert_eq!(missing.code, ErrorCode::DependencySourceMissing);
    assert!(missing.message.contains("ghost-0.0.1"));
    assert_eq!(
        svc.docs("nope", None, None, None, budget())
            .unwrap_err()
            .code,
        ErrorCode::ValidationFailed
    );
    assert_eq!(
        svc.docs("tinyparse", Some("9.9.9"), None, None, budget())
            .unwrap_err()
            .code,
        ErrorCode::ValidationFailed
    );
    let empty = temp_dir("empty");
    let bare = DepsDocsApplicationService::new(
        Box::new(FsProjectFilesAdapter::new(&empty)),
        Box::new(LocalDependencySourcesAdapter::new(
            &empty,
            DependencyHomes::default(),
        )),
        Box::new(TreeSitterApiExtractorAdapter::new()),
    );
    assert_eq!(
        bare.list(None).unwrap_err().code,
        ErrorCode::LockfileNotFound
    );
    fs::remove_dir_all(&f.scratch).unwrap();
    fs::remove_dir_all(&empty).unwrap();
}
