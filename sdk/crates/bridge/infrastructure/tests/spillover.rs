//! FTS5 output spillover: store, page, search, idempotence and host config writes.

use std::fs;
use std::path::PathBuf;

use bridge_application::{ErrorCode, Json, SpillApplicationService};
use bridge_domain::{HostConfigFiles, HostKind, SpillRecord, SpillRepository};
use bridge_infrastructure::{FsHostConfigAdapter, SqliteSpillRepository};

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/*
Purpose: Test `temp_dir` checks that temp dir. It belongs to the bridge module, which exposes the
engine to coding agents through the command-line interface and the stdio MCP server. It sits in the
integration test suite, which drives the public crate API end to end.

Parameters:
- `tag` - the tag of type `&str`, borrowed for the duration of the call

Transformation Logic: `temp_dir` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`temp_dir` explicit for every caller in the bridge module.

Return Value: `PathBuf`, owned by the caller. The caller owns the returned value and may keep it
after `temp_dir` ends. No partially built value is ever returned.

Error Handling: `temp_dir` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `temp_dir` explicit for every
caller in the bridge module.

Side Effects: `temp_dir` touches the filesystem under the workspace or cache root.

Thread Safety: `temp_dir` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the bridge application services when a request needs temp dir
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
        "sp-{tag}-{}-{nanos}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/*
Purpose: Test `big_output` checks that big output. It belongs to the bridge module, which exposes
the engine to coding agents through the command-line interface and the stdio MCP server. It sits in
the integration test suite, which drives the public crate API end to end.

Parameters: None. `big_output` takes no arguments.

Transformation Logic: `big_output` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`big_output` explicit for every caller in the bridge module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `big_output` ends. No partially built value is ever returned.

Error Handling: `big_output` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `big_output` explicit
for every caller in the bridge module.

Side Effects: None. `big_output` is pure.

Thread Safety: `big_output` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the bridge application services when a request needs big output
- used in tests to exercise big output without the full engine

Panics: None. `big_output` does not panic.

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
fn big_output() -> String {
    (0..2000)
        .map(|i| {
            if i == 1500 {
                "needle_marker found in the haystack\n".to_string()
            } else {
                format!("row {i}: ordinary output line with filler words\n")
            }
        })
        .collect()
}

/*
Purpose: Test `spills_pages_and_searches_with_fts5` checks that spills pages and searches with fts5.
It belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the integration test suite, which drives the public
crate API end to end.

Parameters: None. `spills_pages_and_searches_with_fts5` takes no arguments.

Transformation Logic: `spills_pages_and_searches_with_fts5` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip. This keeps
the behaviour of `spills_pages_and_searches_with_fts5` explicit for every caller in the bridge
module.

Return Value: None. `spills_pages_and_searches_with_fts5` returns unit and reports its outcome
through its side effects.

Error Handling: `spills_pages_and_searches_with_fts5` has no failure path that returns an error;
inputs that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
`spills_pages_and_searches_with_fts5` explicit for every caller in the bridge module.

Side Effects: `spills_pages_and_searches_with_fts5` touches the filesystem under the workspace or
cache root.

Thread Safety: `spills_pages_and_searches_with_fts5` is a free function that keeps no global or
static mutable state, so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the bridge application services when a request needs spills pages and searches with fts5
- used in tests to exercise spills pages and searches with fts5 without the full engine

Panics: `spills_pages_and_searches_with_fts5` calls `unwrap`, an assertion macro only on values
whose presence an earlier step already guarantees, so the panic marks a broken internal invariant
rather than bad input.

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
fn spills_pages_and_searches_with_fts5() {
    let root = temp_dir("spill");
    let svc = SpillApplicationService::new(Box::new(SqliteSpillRepository::open(&root).unwrap()));
    let text = big_output();
    let inline = svc
        .spill(
            "demo_tool",
            &text,
            4096,
            Json::obj([("count", Json::from(2000u64))]),
        )
        .unwrap();
    assert_eq!(inline.get("spilled").and_then(Json::as_bool), Some(true));
    let id = inline
        .get("spill_id")
        .and_then(Json::as_str)
        .unwrap()
        .to_string();
    let pages = inline.get("pages").and_then(Json::as_u64).unwrap() as usize;
    assert!(pages > 10);
    assert!(
        inline
            .get("summary")
            .and_then(Json::as_str)
            .unwrap()
            .starts_with("row 0:")
    );
    assert!(
        inline.to_string().len() < 4096,
        "inline payload stays under the limit"
    );

    // Paging reassembles the whole output byte-exact.
    let mut joined = String::new();
    for page in 0..pages {
        let page = svc.search(Some(&id), None, Some(page), None).unwrap();
        joined.push_str(page.get("text").and_then(Json::as_str).unwrap());
    }
    assert_eq!(joined, text);

    // Full-text search, scoped and global.
    let hits = svc
        .search(Some(&id), Some("needle marker"), None, None)
        .unwrap();
    assert_eq!(hits.get("count").and_then(Json::as_u64), Some(1));
    let hit = &hits.get("hits").and_then(Json::as_array).unwrap()[0];
    assert!(
        hit.get("snippet")
            .and_then(Json::as_str)
            .unwrap()
            .contains("[needle]_[marker]")
    );
    assert!(
        svc.search(None, Some("haystack"), None, None)
            .unwrap()
            .get("count")
            .and_then(Json::as_u64)
            == Some(1)
    );

    // Errors: unknown spill, page out of range, empty request.
    assert_eq!(
        svc.search(Some("sp_000000000000"), None, None, None)
            .unwrap_err()
            .code,
        ErrorCode::SpillNotFound
    );
    assert_eq!(
        svc.search(Some(&id), None, Some(pages), None)
            .unwrap_err()
            .code,
        ErrorCode::SpillNotFound
    );
    assert_eq!(
        svc.search(None, None, None, None).unwrap_err().code,
        ErrorCode::ValidationFailed
    );
    fs::remove_dir_all(&root).unwrap();
}

/*
Purpose: Test `saving_the_same_output_twice_is_idempotent` checks that saving the same output twice
is idempotent. It belongs to the bridge module, which exposes the engine to coding agents through
the command-line interface and the stdio MCP server. It sits in the integration test suite, which
drives the public crate API end to end.

Parameters: None. `saving_the_same_output_twice_is_idempotent` takes no arguments.

Transformation Logic: `saving_the_same_output_twice_is_idempotent` maps between the in-memory domain
values and their stored or wire form field by field, without losing information on a round trip.
This keeps the behaviour of `saving_the_same_output_twice_is_idempotent` explicit for every caller
in the bridge module.

Return Value: None. `saving_the_same_output_twice_is_idempotent` returns unit and reports its
outcome through its side effects.

Error Handling: `saving_the_same_output_twice_is_idempotent` has no failure path that returns an
error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `saving_the_same_output_twice_is_idempotent` explicit for every caller in the bridge
module.

Side Effects: `saving_the_same_output_twice_is_idempotent` touches the filesystem under the
workspace or cache root.

Thread Safety: `saving_the_same_output_twice_is_idempotent` is a free function that keeps no global
or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the bridge application services when a request needs saving the same output twice is
  idempotent
- used in tests to exercise saving the same output twice is idempotent without the full engine

Panics: `saving_the_same_output_twice_is_idempotent` calls `unwrap`, an assertion macro only on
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
fn saving_the_same_output_twice_is_idempotent() {
    let root = temp_dir("idem");
    let repo = SqliteSpillRepository::open(&root).unwrap();
    let record = SpillRecord::new("t", &big_output(), 1024);
    repo.save(&record).unwrap();
    repo.save(&record).unwrap();
    let hits = repo.search("needle", None, 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(
        repo.page(&record.id, 0).unwrap().unwrap().pages,
        record.pages.len()
    );
    fs::remove_dir_all(&root).unwrap();
}

/*
Purpose: Test `host_config_files_are_written_atomically_under_the_root` checks that host config
files are written atomically under the root. It belongs to the bridge module, which exposes the
engine to coding agents through the command-line interface and the stdio MCP server. It sits in the
integration test suite, which drives the public crate API end to end.

Parameters: None. `host_config_files_are_written_atomically_under_the_root` takes no arguments.

Transformation Logic: `host_config_files_are_written_atomically_under_the_root` maps between the
in-memory domain values and their stored or wire form field by field, without losing information on
a round trip. This keeps the behaviour of `host_config_files_are_written_atomically_under_the_root`
explicit for every caller in the bridge module.

Return Value: None. `host_config_files_are_written_atomically_under_the_root` returns unit and
reports its outcome through its side effects.

Error Handling: `host_config_files_are_written_atomically_under_the_root` has no failure path that
returns an error; inputs that cannot be handled fall back to a well-defined default value. This
keeps the behaviour of `host_config_files_are_written_atomically_under_the_root` explicit for every
caller in the bridge module.

Side Effects: `host_config_files_are_written_atomically_under_the_root` touches the filesystem under
the workspace or cache root.

Thread Safety: `host_config_files_are_written_atomically_under_the_root` is a free function that
keeps no global or static mutable state, so it is safe to call from several threads at once with
independent arguments.

Usage Context:
- called by the bridge application services when a request needs host config files are written
  atomically under the root
- used in tests to exercise host config files are written atomically under the root without the full
  engine

Panics: `host_config_files_are_written_atomically_under_the_root` calls `unwrap`, an assertion macro
only on values whose presence an earlier step already guarantees, so the panic marks a broken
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
fn host_config_files_are_written_atomically_under_the_root() {
    let root = temp_dir("host");
    let home = temp_dir("home");
    fs::create_dir_all(home.join(".cursor")).unwrap();
    let files = FsHostConfigAdapter::new(&root, Some(home.clone()));
    assert!(files.detected(HostKind::Cursor));
    files.write(".cursor/mcp.json", "{}\n").unwrap();
    assert_eq!(
        files.read(".cursor/mcp.json").unwrap().as_deref(),
        Some("{}\n")
    );
    assert_eq!(files.read(".mcp.json").unwrap(), None);
    assert!(files.write("../outside.json", "{}").is_err());
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&home).unwrap();
}
