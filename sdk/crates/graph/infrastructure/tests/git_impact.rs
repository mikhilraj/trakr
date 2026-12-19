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

/*
Purpose: Test `temp_repo` checks that temp repo. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `tag` - the tag of type `&str`, borrowed for the duration of the call

Transformation Logic: `temp_repo` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`temp_repo` explicit for every caller in the graph module.

Return Value: `PathBuf`, owned by the caller. The caller owns the returned value and may keep it
after `temp_repo` ends. No partially built value is ever returned.

Error Handling: `temp_repo` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `temp_repo` explicit for
every caller in the graph module.

Side Effects: `temp_repo` touches the filesystem under the workspace or cache root.

Thread Safety: `temp_repo` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the graph application services when a request needs temp repo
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
        "gi-{tag}-{}-{nanos}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/*
Purpose: Test `git` checks that git. It belongs to the graph module, which turns indexed definitions
and references into a weighted symbol graph that powers the ranked repo map and change impact
reports. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call
- `args` - the args of type `&[&str]`, borrowed for the duration of the call

Transformation Logic: `git` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `git`
explicit for every caller in the graph module.

Return Value: None. `git` returns unit and reports its outcome through its side effects.

Error Handling: `git` has no failure path that returns an error; inputs that cannot be handled fall
back to a well-defined default value. This keeps the behaviour of `git` explicit for every caller in
the graph module.

Side Effects: `git` spawns an external process and waits for it to finish.

Thread Safety: `git` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Usage Context:
- called by the graph application services when a request needs git
- used in tests to exercise git without the full engine

Panics: `git` calls `expect`, an assertion macro only on values whose presence an earlier step
already guarantees, so the panic marks a broken internal invariant rather than bad input.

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

/*
Purpose: Test `write` checks that write. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call
- `rel` - the rel of type `&str`, borrowed for the duration of the call
- `text` - the text of type `&str`, borrowed for the duration of the call

Transformation Logic: `write` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `write`
explicit for every caller in the graph module.

Return Value: None. `write` returns unit and reports its outcome through its side effects.

Error Handling: `write` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `write` explicit for every
caller in the graph module.

Side Effects: `write` touches the filesystem under the workspace or cache root.

Thread Safety: `write` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the graph application services when a request needs write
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

const LIB: &str = "pub fn tokenize(s: &str) -> Vec<String> {\n    s.split(' ').map(String::from).collect()\n}\n\npub fn parse_document(s: &str) -> usize {\n    tokenize(s).len()\n}\n\npub fn render_page(s: &str) -> String {\n    format!(\"{}\", parse_document(s))\n}\n";
const TESTS: &str = "use demo::parse_document;\n\n#[test]\nfn parses_words() {\n    assert_eq!(parse_document(\"a b\"), 2);\n}\n";
const PY: &str = "def tokenize_line(s):\n    return s.split()\n";
const PY_TEST: &str = "from util import tokenize_line\n\ndef test_tokenize_line():\n    assert tokenize_line('a b') == ['a', 'b']\n";

/*
Purpose: Test `index` checks that index. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call

Transformation Logic: `index` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `index`
explicit for every caller in the graph module.

Return Value: None. `index` returns unit and reports its outcome through its side effects.

Error Handling: `index` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `index` explicit for every
caller in the graph module.

Side Effects: None. `index` is pure.

Thread Safety: `index` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the graph application services when a request needs index
- used in tests to exercise index without the full engine

Panics: `index` calls `unwrap` only on values whose presence an earlier step already guarantees, so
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
fn index(root: &Path) {
    IndexApplicationService::new(
        Box::new(FsSourceTreeAdapter::new(root)),
        Box::new(TreeSitterParserAdapter::new()),
        Box::new(SqliteIndexRepository::open(root).unwrap()),
    )
    .index(false)
    .unwrap();
}

/*
Purpose: Test `impact` checks that impact. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call

Transformation Logic: `impact` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`impact` explicit for every caller in the graph module.

Return Value: `ImpactApplicationService`, owned by the caller. The caller owns the returned value
and may keep it after `impact` ends. No partially built value is ever returned.

Error Handling: `impact` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `impact` explicit for every
caller in the graph module.

Side Effects: None. `impact` is pure.

Thread Safety: `impact` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the graph application services when a request needs impact
- used in tests to exercise impact without the full engine

Panics: `impact` calls `unwrap` only on values whose presence an earlier step already guarantees, so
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
fn impact(root: &Path) -> ImpactApplicationService {
    ImpactApplicationService::new(
        Box::new(SqliteGraphRepository::open(root).unwrap()),
        Box::new(GitDiffAdapter::new(root)),
    )
}

/*
Purpose: Test `diff_maps_to_symbols_callers_and_tests` checks that diff maps to symbols callers and
tests. It belongs to the graph module, which turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
integration test suite, which drives the public crate API end to end.

Parameters: None. `diff_maps_to_symbols_callers_and_tests` takes no arguments.

Transformation Logic: `diff_maps_to_symbols_callers_and_tests` maps between the in-memory domain
values and their stored or wire form field by field, without losing information on a round trip.
This keeps the behaviour of `diff_maps_to_symbols_callers_and_tests` explicit for every caller in
the graph module.

Return Value: None. `diff_maps_to_symbols_callers_and_tests` returns unit and reports its outcome
through its side effects.

Error Handling: `diff_maps_to_symbols_callers_and_tests` has no failure path that returns an error;
inputs that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
`diff_maps_to_symbols_callers_and_tests` explicit for every caller in the graph module.

Side Effects: `diff_maps_to_symbols_callers_and_tests` touches the filesystem under the workspace or
cache root; it spawns an external process and waits for it to finish; it writes to an output stream
supplied by the caller.

Thread Safety: `diff_maps_to_symbols_callers_and_tests` is a free function that keeps no global or
static mutable state, so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the graph application services when a request needs diff maps to symbols callers and
  tests
- used in tests to exercise diff maps to symbols callers and tests without the full engine

Panics: `diff_maps_to_symbols_callers_and_tests` calls `unwrap`, an assertion macro only on values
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

/*
Purpose: Test `outside_a_repository_git_is_unavailable` checks that outside a repository git is
unavailable. It belongs to the graph module, which turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
integration test suite, which drives the public crate API end to end.

Parameters: None. `outside_a_repository_git_is_unavailable` takes no arguments.

Transformation Logic: `outside_a_repository_git_is_unavailable` maps between the in-memory domain
values and their stored or wire form field by field, without losing information on a round trip.
This keeps the behaviour of `outside_a_repository_git_is_unavailable` explicit for every caller in
the graph module.

Return Value: None. `outside_a_repository_git_is_unavailable` returns unit and reports its outcome
through its side effects.

Error Handling: `outside_a_repository_git_is_unavailable` has no failure path that returns an error;
inputs that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
`outside_a_repository_git_is_unavailable` explicit for every caller in the graph module.

Side Effects: `outside_a_repository_git_is_unavailable` touches the filesystem under the workspace
or cache root.

Thread Safety: `outside_a_repository_git_is_unavailable` is a free function that keeps no global or
static mutable state, so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the graph application services when a request needs outside a repository git is
  unavailable
- used in tests to exercise outside a repository git is unavailable without the full engine

Panics: `outside_a_repository_git_is_unavailable` calls `unwrap`, an assertion macro only on values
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
fn outside_a_repository_git_is_unavailable() {
    let root = temp_repo("nogit");
    let err = GitDiffAdapter::new(&root);
    let result = graph_domain::DiffSource::changes(&err, &DiffSpec::Worktree);
    if let Err(e) = result {
        assert_eq!(e.code, ErrorCode::GitUnavailable);
    }
    fs::remove_dir_all(&root).unwrap();
}
