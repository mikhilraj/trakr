//! Incremental indexing over a real tree: content-hash skips, removals, ignore rules and FTS5.

use std::fs;
use std::path::{Path, PathBuf};

use indexer_application::IndexApplicationService;
use indexer_infrastructure::{FsSourceTreeAdapter, SqliteIndexRepository, TreeSitterParserAdapter};
use shared_api_domain::ErrorCode;

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn temp_repo(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "ix-{tag}-{}-{nanos}-{}",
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

fn service(root: &Path) -> IndexApplicationService {
    IndexApplicationService::new(
        Box::new(FsSourceTreeAdapter::new(root)),
        Box::new(TreeSitterParserAdapter::new()),
        Box::new(SqliteIndexRepository::open(root).unwrap()),
    )
}

#[test]
fn indexes_incrementally_and_searches_with_fts5() {
    let root = temp_repo("incremental");
    write(
        &root,
        "src/lib.rs",
        "/// Computes the checksum.\npub fn compute_checksum(data: &[u8]) -> u32 { data.len() as u32 }\n",
    );
    write(
        &root,
        "web/app.ts",
        "export function renderWidget(name: string) { return name; }\n",
    );
    write(
        &root,
        "py/util.py",
        "def parse_header(line):\n    return line\n",
    );
    write(&root, "android/Main.kt", "fun startService() {}\n");
    write(&root, "ios/App.swift", "func launchApp() {}\n");
    write(&root, "notes.md", "# not code\n");
    write(
        &root,
        "node_modules/dep/index.ts",
        "export function hidden() {}\n",
    );
    write(&root, "build/gen.rs", "fn generated() {}\n");
    write(&root, ".gitignore", "build/\n");

    let svc = service(&root);
    assert_eq!(
        svc.search("x", None, None, None).unwrap_err().code,
        ErrorCode::RepoNotIndexed
    );

    let first = svc.index(false).unwrap();
    assert_eq!(first.scanned, 5, "ignored and non-source files are skipped");
    assert_eq!(first.indexed, 5);
    assert_eq!(first.stats.by_language.len(), 5);

    let second = svc.index(false).unwrap();
    assert_eq!((second.indexed, second.unchanged), (0, 5));

    write(
        &root,
        "src/lib.rs",
        "pub fn compute_checksum_v2(data: &[u8]) -> u32 { 0 }\n",
    );
    fs::remove_file(root.join("ios/App.swift")).unwrap();
    let third = svc.index(false).unwrap();
    assert_eq!((third.indexed, third.unchanged, third.removed), (1, 3, 1));
    assert_eq!(svc.index(true).unwrap().indexed, 4);

    let hits = svc.search("checksum", None, None, None).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].name, "compute_checksum_v2");
    let camel = svc
        .search("widget", None, None, Some("typescript"))
        .unwrap();
    assert_eq!(
        camel[0].name, "renderWidget",
        "camelCase words are searchable"
    );
    assert!(
        svc.search("launch", None, None, None).unwrap().is_empty(),
        "removed file is gone"
    );
    assert!(
        svc.search("header", Some(5), Some("function"), Some("python"))
            .unwrap()
            .len()
            == 1
    );
    assert_eq!(
        svc.search("x", None, Some("bogus"), None).unwrap_err().code,
        ErrorCode::ValidationFailed
    );
    assert_eq!(
        svc.search("x", None, None, Some("cobol")).unwrap_err().code,
        ErrorCode::LanguageUnsupported
    );
    fs::remove_dir_all(&root).unwrap();
}
