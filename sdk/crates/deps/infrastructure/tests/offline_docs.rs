//! Lockfile-exact dependency docs from local fixture caches, one per ecosystem. No network.

use std::fs;
use std::path::{Path, PathBuf};

use deps_application::DepsDocsApplicationService;
use deps_domain::{DependencySources, LockedPackage};
use deps_infrastructure::{
    DependencyHomes, FsProjectFilesAdapter, LocalDependencySourcesAdapter,
    TreeSitterApiExtractorAdapter,
};
use shared_api_domain::{ByteBudget, Ecosystem, ErrorCode};

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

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

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

struct Fixture {
    root: PathBuf,
    homes: DependencyHomes,
    scratch: PathBuf,
}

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

fn service(f: &Fixture) -> DepsDocsApplicationService {
    DepsDocsApplicationService::new(
        Box::new(FsProjectFilesAdapter::new(&f.root)),
        Box::new(LocalDependencySourcesAdapter::new(&f.root, f.homes.clone())),
        Box::new(TreeSitterApiExtractorAdapter::new()),
    )
}

fn budget() -> ByteBudget {
    ByteBudget::new(8192).unwrap()
}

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

fn locked(
    ecosystem: Ecosystem,
    name: &str,
    version: &str,
    location: Option<&str>,
) -> LockedPackage {
    LockedPackage {
        ecosystem,
        name: name.to_string(),
        version: version.to_string(),
        lockfile: "lock".to_string(),
        location: location.map(str::to_string),
    }
}

fn assert_inside(source: &deps_domain::PackageSource, root: &Path) {
    let root = root.canonicalize().unwrap();
    for file in &source.files {
        let file = Path::new(file).canonicalize().unwrap();
        assert!(
            file.starts_with(&root),
            "{} escaped {}",
            file.display(),
            root.display()
        );
    }
}

#[test]
fn refuses_package_paths_that_climb_out_or_are_absolute() {
    let scratch = temp_dir("traversal");
    let root = scratch.join("project");
    let cargo_home = scratch.join("cargo-home");
    // A secret outside every cache root that a hostile package tries to reach.
    write(&scratch, "secret/passwd.rs", "pub fn leaked() {}\n");
    write(
        &scratch,
        "secret/passwd.d.ts",
        "export declare function leaked(): void;\n",
    );
    write(&scratch, "secret/passwd.py", "def leaked():\n    pass\n");
    let secret_abs = scratch.join("secret").canonicalize().unwrap();
    let registry = cargo_home.join("registry/src/index");
    // Cargo: `[lib] path` climbing out with `..`, and an absolute `[lib] path`.
    write(
        &registry,
        "climb-1.0.0/Cargo.toml",
        "[package]\nname = \"climb\"\n\n[lib]\npath = \"../../../../secret/passwd.rs\"\n",
    );
    write(
        &registry,
        "abs-1.0.0/Cargo.toml",
        &format!(
            "[package]\nname = \"abs\"\n\n[lib]\npath = \"{}/passwd.rs\"\n",
            secret_abs.display()
        ),
    );
    write(&registry, "climb-1.0.0/src/lib.rs", "pub fn inside() {}\n");
    write(&registry, "abs-1.0.0/src/lib.rs", "pub fn inside() {}\n");
    // PyPI: top_level.txt naming `../../..` and an absolute module path.
    let site = root.join(".venv/lib/python3.12/site-packages");
    write(
        &site,
        "evil-1.0.dist-info/top_level.txt",
        &format!(
            "../../../../../secret/passwd\n{}/passwd\n",
            secret_abs.display()
        ),
    );
    write(
        &site,
        "evil-1.0.dist-info/RECORD",
        "../../../../../secret/passwd.py,,\n",
    );
    let adapter = LocalDependencySourcesAdapter::new(
        &root,
        DependencyHomes {
            cargo_home: Some(cargo_home.clone()),
            gradle_home: None,
            gradle_sources: Some(scratch.join("gradle-sources")),
            virtual_env: None,
        },
    );
    for name in ["climb", "abs"] {
        let found = adapter
            .locate(&locked(Ecosystem::Cargo, name, "1.0.0", None))
            .unwrap();
        assert_inside(&found, &registry);
        assert!(found.files.iter().all(|f| !f.contains("passwd")));
    }
    let hostile = [
        locked(Ecosystem::Cargo, "../../../../../secret/passwd", "1", None),
        locked(Ecosystem::Npm, "x", "1", Some("../secret")),
        locked(
            Ecosystem::Npm,
            "x",
            "1",
            Some(&secret_abs.display().to_string()),
        ),
        locked(Ecosystem::Npm, "../../secret", "1", None),
        locked(Ecosystem::Pypi, "evil", "1.0", None),
        locked(Ecosystem::Gradle, "..:..", "../secret", None),
        locked(Ecosystem::SwiftPm, "../../secret", "1", None),
        locked(Ecosystem::SwiftPm, "/etc", "1", None),
    ];
    for pkg in &hostile {
        let err = adapter.locate(pkg).unwrap_err();
        assert_eq!(err.code, ErrorCode::DependencySourceMissing, "{pkg:?}");
    }
    fs::remove_dir_all(&scratch).unwrap();
}

#[cfg(unix)]
#[test]
fn refuses_symlinks_that_point_outside_the_package_root() {
    let scratch = temp_dir("symlink");
    let root = scratch.join("project");
    write(
        &scratch,
        "secret/index.d.ts",
        "export declare function leaked(): void;\n",
    );
    write(&scratch, "secret/package.json", "{}");
    fs::create_dir_all(root.join("node_modules")).unwrap();
    std::os::unix::fs::symlink(scratch.join("secret"), root.join("node_modules/evil")).unwrap();
    let site = root.join(".venv/lib/python3.12/site-packages");
    write(&site, "evil-1.0.dist-info/top_level.txt", "evil\n");
    std::os::unix::fs::symlink(scratch.join("secret"), site.join("evil")).unwrap();
    let adapter = LocalDependencySourcesAdapter::new(&root, DependencyHomes::default());
    for pkg in [
        locked(Ecosystem::Npm, "evil", "1.0", None),
        locked(Ecosystem::Pypi, "evil", "1.0", None),
    ] {
        let err = adapter.locate(&pkg).unwrap_err();
        assert_eq!(err.code, ErrorCode::DependencySourceMissing, "{pkg:?}");
    }
    fs::remove_dir_all(&scratch).unwrap();
}
