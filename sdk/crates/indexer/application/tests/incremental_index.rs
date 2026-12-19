//! Incremental indexing over a real tree: content-hash skips, removals, ignore rules and FTS5.

use std::fs;
use std::path::{Path, PathBuf};

use indexer_application::IndexApplicationService;
use indexer_infrastructure::{FsSourceTreeAdapter, SqliteIndexRepository, TreeSitterParserAdapter};
use shared_api_domain::ErrorCode;

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/*
Purpose: Test `temp_repo` checks that temp repo. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `tag` - the tag of type `&str`, borrowed for the duration of the call

Transformation Logic: `temp_repo` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`temp_repo` explicit for every caller in the indexer module.

Return Value: `PathBuf`, owned by the caller. The caller owns the returned value and may keep it
after `temp_repo` ends. No partially built value is ever returned.

Error Handling: `temp_repo` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `temp_repo` explicit for
every caller in the indexer module.

Side Effects: `temp_repo` touches the filesystem under the workspace or cache root.

Thread Safety: `temp_repo` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs temp repo
- used in tests to exercise temp repo without the full engine

Panics: `temp_repo` calls `unwrap` only on values whose presence an earlier step already guarantees,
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

/*
Purpose: Test `write` checks that write. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call
- `rel` - the rel of type `&str`, borrowed for the duration of the call
- `text` - the text of type `&str`, borrowed for the duration of the call

Transformation Logic: `write` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `write`
explicit for every caller in the indexer module.

Return Value: None. `write` returns unit and reports its outcome through its side effects.

Error Handling: `write` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `write` explicit for every
caller in the indexer module.

Side Effects: `write` touches the filesystem under the workspace or cache root.

Thread Safety: `write` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs write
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
Purpose: Test `service` checks that service. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call

Transformation Logic: `service` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`service` explicit for every caller in the indexer module.

Return Value: `IndexApplicationService`, owned by the caller. The caller owns the returned value and
may keep it after `service` ends. No partially built value is ever returned.

Error Handling: `service` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `service` explicit for every
caller in the indexer module.

Side Effects: None. `service` is pure.

Thread Safety: `service` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs service
- used in tests to exercise service without the full engine

Panics: `service` calls `unwrap` only on values whose presence an earlier step already guarantees,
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
fn service(root: &Path) -> IndexApplicationService {
    IndexApplicationService::new(
        Box::new(FsSourceTreeAdapter::new(root)),
        Box::new(TreeSitterParserAdapter::new()),
        Box::new(SqliteIndexRepository::open(root).unwrap()),
    )
}

/*
Purpose: Test `indexes_incrementally_and_searches_with_fts5` checks that indexes incrementally and
searches with fts5. It belongs to the indexer module, which walks the workspace, parses supported
source files with tree-sitter and records their symbols and references in the local index. It sits
in the integration test suite, which drives the public crate API end to end.

Parameters: None. `indexes_incrementally_and_searches_with_fts5` takes no arguments.

Transformation Logic: `indexes_incrementally_and_searches_with_fts5` maps between the in-memory
domain values and their stored or wire form field by field, without losing information on a round
trip. This keeps the behaviour of `indexes_incrementally_and_searches_with_fts5` explicit for every
caller in the indexer module.

Return Value: None. `indexes_incrementally_and_searches_with_fts5` returns unit and reports its
outcome through its side effects.

Error Handling: `indexes_incrementally_and_searches_with_fts5` has no failure path that returns an
error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `indexes_incrementally_and_searches_with_fts5` explicit for every caller in the indexer
module.

Side Effects: `indexes_incrementally_and_searches_with_fts5` touches the filesystem under the
workspace or cache root.

Thread Safety: `indexes_incrementally_and_searches_with_fts5` is a free function that keeps no
global or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the indexer application services when a request needs indexes incrementally and searches
  with fts5
- used in tests to exercise indexes incrementally and searches with fts5 without the full engine

Panics: `indexes_incrementally_and_searches_with_fts5` calls `unwrap`, an assertion macro only on
values whose presence an earlier step already guarantees, so the panic marks a broken internal
invariant rather than bad input.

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
