//! FTS5 output spillover: store, page, search, idempotence and host config writes.

use std::fs;
use std::path::PathBuf;

use bridge_application::{ErrorCode, Json, SpillApplicationService};
use bridge_domain::{HostConfigFiles, HostKind, SpillRecord, SpillRepository};
use bridge_infrastructure::{FsHostConfigAdapter, SqliteSpillRepository};

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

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

#[test]
fn host_config_writes_leave_no_temporary_file_and_refuse_absolute_paths() {
    let root = temp_dir("host-tmp");
    let files = FsHostConfigAdapter::new(&root, None);
    files.write(".cursor/mcp.json", "{\"a\":1}\n").unwrap();
    files.write(".cursor/mcp.json", "{\"a\":2}\n").unwrap();
    let names: Vec<String> = fs::read_dir(root.join(".cursor"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["mcp.json".to_string()]);
    assert!(files.write("/etc/passwd", "x").is_err());
    assert!(files.write("../../etc/passwd", "x").is_err());
    assert!(files.read("/etc/passwd").is_err());
    fs::remove_dir_all(&root).unwrap();
}

#[cfg(unix)]
#[test]
fn host_config_refuses_symlinks_that_escape_the_root() {
    let root = temp_dir("host-link");
    let outside = temp_dir("host-outside");
    fs::write(outside.join("secret.json"), "secret").unwrap();
    // A parent directory that is a symlink out of the root.
    std::os::unix::fs::symlink(&outside, root.join(".cursor")).unwrap();
    // A file that is a symlink out of the root, and one that dangles out of it.
    std::os::unix::fs::symlink(outside.join("secret.json"), root.join(".mcp.json")).unwrap();
    std::os::unix::fs::symlink(outside.join("new.json"), root.join("dangling.json")).unwrap();
    let files = FsHostConfigAdapter::new(&root, None);
    assert!(files.write(".cursor/mcp.json", "{}").is_err());
    assert!(files.write(".cursor/deeper/mcp.json", "{}").is_err());
    assert!(files.read(".cursor/secret.json").is_err());
    assert!(files.read(".mcp.json").is_err());
    assert!(files.write(".mcp.json", "{}").is_err());
    assert!(files.write("dangling.json", "{}").is_err());
    assert_eq!(
        fs::read_to_string(outside.join("secret.json")).unwrap(),
        "secret"
    );
    assert!(!outside.join("mcp.json").exists());
    assert!(!outside.join("deeper").exists());
    assert!(!outside.join("new.json").exists());
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&outside).unwrap();
}
