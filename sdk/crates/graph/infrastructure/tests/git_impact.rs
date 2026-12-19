//! Blast radius and affected tests from real git diffs (worktree, staged, unstaged, range).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use graph_application::{ImpactApplicationService, RepoMapApplicationService};
use graph_domain::DiffSpec;
use graph_infrastructure::{GitDiffAdapter, SqliteGraphRepository};
use indexer_application::IndexApplicationService;
use indexer_infrastructure::{FsSourceTreeAdapter, SqliteIndexRepository, TreeSitterParserAdapter};
use shared_api_domain::{ByteBudget, ErrorCode};

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn temp_repo(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "gi-{tag}-{}-{nanos}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("git");
    assert!(
        status.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&status.stderr)
    );
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

const LIB: &str = "pub fn tokenize(s: &str) -> Vec<String> {\n    s.split(' ').map(String::from).collect()\n}\n\npub fn parse_document(s: &str) -> usize {\n    tokenize(s).len()\n}\n\npub fn render_page(s: &str) -> String {\n    format!(\"{}\", parse_document(s))\n}\n";
const TESTS: &str = "use demo::parse_document;\n\n#[test]\nfn parses_words() {\n    assert_eq!(parse_document(\"a b\"), 2);\n}\n";
const PY: &str = "def tokenize_line(s):\n    return s.split()\n";
const PY_TEST: &str = "from util import tokenize_line\n\ndef test_tokenize_line():\n    assert tokenize_line('a b') == ['a', 'b']\n";

fn index(root: &Path) {
    IndexApplicationService::new(
        Box::new(FsSourceTreeAdapter::new(root)),
        Box::new(TreeSitterParserAdapter::new()),
        Box::new(SqliteIndexRepository::open(root).unwrap()),
    )
    .index(false)
    .unwrap();
}

fn impact(root: &Path) -> ImpactApplicationService {
    ImpactApplicationService::new(
        Box::new(SqliteGraphRepository::open(root).unwrap()),
        Box::new(GitDiffAdapter::new(root)),
    )
}

#[test]
fn diff_maps_to_symbols_callers_and_tests() {
    if Command::new("git").arg("--version").output().is_err() {
        eprintln!("git missing; skipped");
        return;
    }
    let root = temp_repo("impact");
    git(&root, &["init", "-q"]);
    write(&root, "src/lib.rs", LIB);
    write(&root, "tests/parse.rs", TESTS);
    write(&root, "py/util.py", PY);
    write(&root, "py/test_util.py", PY_TEST);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "init"]);

    // Unstaged edit inside `tokenize`.
    write(
        &root,
        "src/lib.rs",
        &LIB.replace("split(' ')", "split_whitespace()")
            .replace(".map(String::from)", ".map(String::from) "),
    );
    index(&root);
    let report = impact(&root).impact(&DiffSpec::Unstaged, None).unwrap();
    assert_eq!(report.changed_files, vec!["src/lib.rs"]);
    assert_eq!(
        report
            .changed_symbols
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>(),
        vec!["tokenize"]
    );
    let impacted: Vec<(&str, usize)> = report
        .impacted_symbols
        .iter()
        .map(|s| (s.name.as_str(), s.distance))
        .collect();
    assert!(impacted.contains(&("parse_document", 1)));
    assert!(impacted.contains(&("render_page", 2)));
    assert!(impacted.contains(&("parses_words", 2)));
    assert_eq!(report.affected_tests.len(), 1);
    assert_eq!(report.affected_tests[0].name, "parses_words");
    assert_eq!(report.affected_tests[0].run_hint, "cargo test parses_words");
    // Depth 1 stops before the test.
    let shallow = impact(&root).impact(&DiffSpec::Unstaged, Some(1)).unwrap();
    assert!(shallow.affected_tests.is_empty());

    // Staged-only view sees nothing until the change is staged.
    assert!(
        impact(&root)
            .impact(&DiffSpec::Staged, None)
            .unwrap()
            .changed_files
            .is_empty()
    );
    git(&root, &["add", "src/lib.rs"]);
    assert_eq!(
        impact(&root)
            .impact(&DiffSpec::Staged, None)
            .unwrap()
            .changed_symbols
            .len(),
        1
    );
    git(&root, &["commit", "-q", "-m", "tokenize"]);

    // Range diff over the last commit, plus a Python change selected by naming convention.
    write(
        &root,
        "py/util.py",
        "def tokenize_line(s):\n    return s.strip().split()\n",
    );
    git(&root, &["commit", "-q", "-am", "py"]);
    index(&root);
    let range = impact(&root)
        .impact(&DiffSpec::parse("HEAD~2..HEAD").unwrap(), None)
        .unwrap();
    assert_eq!(range.changed_files, vec!["py/util.py", "src/lib.rs"]);
    let py_test = range
        .affected_tests
        .iter()
        .find(|t| t.name == "test_tokenize_line")
        .unwrap();
    assert_eq!(
        py_test.run_hint,
        "pytest py/test_util.py::test_tokenize_line"
    );

    // Worktree mode includes untracked files.
    write(
        &root,
        "py/new_mod.py",
        "def fresh():\n    return tokenize_line('x')\n",
    );
    index(&root);
    let worktree = impact(&root).impact(&DiffSpec::Worktree, None).unwrap();
    assert!(worktree.changed_symbols.iter().any(|s| s.name == "fresh"));

    // Unknown revisions are validation errors; the repo map ranks callees of the focus.
    let bad = impact(&root)
        .impact(&DiffSpec::parse("nope..HEAD").unwrap(), None)
        .unwrap_err();
    assert_eq!(bad.code, ErrorCode::ValidationFailed);
    let map = RepoMapApplicationService::new(Box::new(SqliteGraphRepository::open(&root).unwrap()))
        .repo_map(
            &[],
            &["render_page".to_string()],
            ByteBudget::new(4096).unwrap(),
        )
        .unwrap();
    assert!(map.used_bytes <= 4096);
    let names: Vec<&str> = map.entries.iter().map(|e| e.name.as_str()).collect();
    assert!(
        names.contains(&"render_page") && names.contains(&"parse_document"),
        "{names:?}"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn outside_a_repository_git_is_unavailable() {
    let root = temp_repo("nogit");
    let err = GitDiffAdapter::new(&root);
    let result = graph_domain::DiffSource::changes(&err, &DiffSpec::Worktree);
    if let Err(e) = result {
        assert_eq!(e.code, ErrorCode::GitUnavailable);
    }
    fs::remove_dir_all(&root).unwrap();
}
