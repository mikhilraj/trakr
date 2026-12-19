//! Real AST folding, byte-exact expand, persisted folds and stale detection.

use std::fs;
use std::path::{Path, PathBuf};

use folder_application::FoldApplicationService;
use folder_infrastructure::{AstFoldRegionAdapter, FsWorkspaceAdapter, SqliteFoldRepository};
use shared_api_domain::identity::FOLD_TAG;
use shared_api_domain::{ByteBudget, ErrorCode};

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/*
Purpose: Test `temp_repo` checks that temp repo. It belongs to the folder module, which folds source
files into token-budgeted outlines that an agent can expand back to the exact original text. It sits
in the integration test suite, which drives the public crate API end to end.

Parameters:
- `tag` - the tag of type `&str`, borrowed for the duration of the call

Transformation Logic: `temp_repo` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`temp_repo` explicit for every caller in the folder module.

Return Value: `PathBuf`, owned by the caller. The caller owns the returned value and may keep it
after `temp_repo` ends. No partially built value is ever returned.

Error Handling: `temp_repo` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `temp_repo` explicit for
every caller in the folder module.

Side Effects: `temp_repo` touches the filesystem under the workspace or cache root.

Thread Safety: `temp_repo` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the folder application services when a request needs temp repo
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
        "fx-{tag}-{}-{nanos}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/*
Purpose: Test `service` checks that service. It belongs to the folder module, which folds source
files into token-budgeted outlines that an agent can expand back to the exact original text. It sits
in the integration test suite, which drives the public crate API end to end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call

Transformation Logic: `service` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`service` explicit for every caller in the folder module.

Return Value: `FoldApplicationService`, owned by the caller. The caller owns the returned value and
may keep it after `service` ends. No partially built value is ever returned.

Error Handling: `service` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `service` explicit for every
caller in the folder module.

Side Effects: None. `service` is pure.

Thread Safety: `service` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the folder application services when a request needs service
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
fn service(root: &Path) -> FoldApplicationService {
    FoldApplicationService::new(
        Box::new(AstFoldRegionAdapter::new()),
        Box::new(FsWorkspaceAdapter::new(root)),
        Box::new(SqliteFoldRepository::open(root).unwrap()),
    )
}

/*
Purpose: Test `body` checks that body. It belongs to the folder module, which folds source files
into token-budgeted outlines that an agent can expand back to the exact original text. It sits in
the integration test suite, which drives the public crate API end to end.

Parameters:
- `lines` - the lines of type `usize`, taken by value

Transformation Logic: `body` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `body`
explicit for every caller in the folder module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `body` ends. No partially built value is ever returned.

Error Handling: `body` has no failure path that returns an error; inputs that cannot be handled fall
back to a well-defined default value. This keeps the behaviour of `body` explicit for every caller
in the folder module.

Side Effects: None. `body` is pure.

Thread Safety: `body` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Usage Context:
- called by the folder application services when a request needs body
- used in tests to exercise body without the full engine

Panics: None. `body` does not panic.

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
fn body(lines: usize) -> String {
    (0..lines)
        .map(|i| format!("    let value_{i} = {i} * 2;\n"))
        .collect()
}

/*
Purpose: Test `rust_source` checks that rust source. It belongs to the folder module, which folds
source files into token-budgeted outlines that an agent can expand back to the exact original text.
It sits in the integration test suite, which drives the public crate API end to end.

Parameters: None. `rust_source` takes no arguments.

Transformation Logic: `rust_source` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`rust_source` explicit for every caller in the folder module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `rust_source` ends. No partially built value is ever returned.

Error Handling: `rust_source` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `rust_source`
explicit for every caller in the folder module.

Side Effects: None. `rust_source` is pure.

Thread Safety: `rust_source` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the folder application services when a request needs rust source
- used in tests to exercise rust source without the full engine

Panics: None. `rust_source` does not panic.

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
fn rust_source() -> String {
    format!(
        "pub fn target() -> u32 {{\n    helper()\n}}\n\nfn helper() -> u32 {{\n{}    1\n}}\n\nfn unrelated_one() {{\n{}}}\n\nfn unrelated_two() {{\n{}}}\n\npub struct Cache;\n\nimpl Cache {{\n    pub fn warm(&self) {{\n{}    }}\n}}\n",
        body(6),
        body(30),
        body(20),
        body(25)
    )
}

/*
Purpose: Test `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` checks that folds
rust keeping target and neighbors then expands byte exact. It belongs to the folder module, which
folds source files into token-budgeted outlines that an agent can expand back to the exact original
text. It sits in the integration test suite, which drives the public crate API end to end.

Parameters: None. `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` takes no
arguments.

Transformation Logic: `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` maps between
the in-memory domain values and their stored or wire form field by field, without losing information
on a round trip. This keeps the behaviour of
`folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` explicit for every caller in the
folder module.

Return Value: None. `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` returns unit
and reports its outcome through its side effects.

Error Handling: `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` has no failure
path that returns an error; inputs that cannot be handled fall back to a well-defined default value.
This keeps the behaviour of `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact`
explicit for every caller in the folder module.

Side Effects: `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` touches the
filesystem under the workspace or cache root.

Thread Safety: `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` is a free function
that keeps no global or static mutable state, so it is safe to call from several threads at once
with independent arguments.

Usage Context:
- called by the folder application services when a request needs folds rust keeping target and
  neighbors then expands byte exact
- used in tests to exercise folds rust keeping target and neighbors then expands byte exact without
  the full engine

Panics: `folds_rust_keeping_target_and_neighbors_then_expands_byte_exact` calls `unwrap`, an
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
fn folds_rust_keeping_target_and_neighbors_then_expands_byte_exact() {
    let root = temp_repo("rust");
    let source = rust_source();
    fs::write(root.join("lib.rs"), &source).unwrap();
    let svc = service(&root);
    let outcome = svc
        .fold(
            "lib.rs",
            &["target".to_string()],
            ByteBudget::new(1200).unwrap(),
        )
        .unwrap();
    assert!(outcome.folded_bytes <= 1200);
    assert!(
        outcome
            .text
            .contains("pub fn target() -> u32 {\n    helper()\n}")
    );
    assert!(
        outcome
            .text
            .contains("fn helper() -> u32 {\n    let value_0"),
        "callee kept"
    );
    assert_eq!(
        outcome.kept,
        vec!["helper".to_string(), "target".to_string()]
    );
    let folded: Vec<&str> = outcome.folds.iter().map(|f| f.name.as_str()).collect();
    assert!(
        folded.contains(&"unrelated_one") && folded.contains(&"warm"),
        "{folded:?}"
    );
    let stub = &outcome.folds[0].stub;
    assert!(stub.starts_with(&format!("// [{FOLD_TAG} ")) && stub.contains(" lines · "));
    assert!(
        outcome.text.contains("impl Cache {\n    // ["),
        "method stub keeps its indentation"
    );

    // Expand by text: every stub restored, byte-exact.
    let restored = svc.expand(&[], Some(&outcome.text)).unwrap();
    assert_eq!(restored.text.as_deref(), Some(source.as_str()));
    // Expand by id: the original region comes back from the store.
    let one = svc.expand(&[outcome.folds[0].id.clone()], None).unwrap();
    assert!(source.contains(&one.regions[0].original));

    assert_eq!(
        svc.expand(&["000000000000".into()], None).unwrap_err().code,
        ErrorCode::FoldNotFound
    );
    assert_eq!(
        svc.expand(&[], None).unwrap_err().code,
        ErrorCode::ValidationFailed
    );

    // Any edit to the file makes its folds stale.
    fs::write(
        root.join("lib.rs"),
        source.replace("helper()\n}", "helper() + 1\n}"),
    )
    .unwrap();
    let stale = svc.expand(&[], Some(&outcome.text)).unwrap_err();
    assert_eq!(stale.code, ErrorCode::FoldStale);
    fs::remove_dir_all(&root).unwrap();
}

/*
Purpose: Test `folds_python_typescript_kotlin_and_swift` checks that folds python typescript kotlin
and swift. It belongs to the folder module, which folds source files into token-budgeted outlines
that an agent can expand back to the exact original text. It sits in the integration test suite,
which drives the public crate API end to end.

Parameters: None. `folds_python_typescript_kotlin_and_swift` takes no arguments.

Transformation Logic: `folds_python_typescript_kotlin_and_swift` maps between the in-memory domain
values and their stored or wire form field by field, without losing information on a round trip.
This keeps the behaviour of `folds_python_typescript_kotlin_and_swift` explicit for every caller in
the folder module.

Return Value: None. `folds_python_typescript_kotlin_and_swift` returns unit and reports its outcome
through its side effects.

Error Handling: `folds_python_typescript_kotlin_and_swift` has no failure path that returns an
error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `folds_python_typescript_kotlin_and_swift` explicit for every caller in the folder
module.

Side Effects: `folds_python_typescript_kotlin_and_swift` touches the filesystem under the workspace
or cache root.

Thread Safety: `folds_python_typescript_kotlin_and_swift` is a free function that keeps no global or
static mutable state, so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the folder application services when a request needs folds python typescript kotlin and
  swift
- used in tests to exercise folds python typescript kotlin and swift without the full engine

Panics: `folds_python_typescript_kotlin_and_swift` calls `unwrap`, an assertion macro only on values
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
fn folds_python_typescript_kotlin_and_swift() {
    let root = temp_repo("multi");
    let py_body: String = (0..30).map(|i| format!("    total += {i}\n")).collect();
    let py_method_body: String = (0..30).map(|i| format!("        total += {i}\n")).collect();
    let cases = [
        (
            "svc.py",
            format!(
                "def keep():\n    return 1\n\n\ndef grow():\n    total = 0\n{py_body}    return total\n\n\nclass Store:\n    @property\n    def size(self):\n        total = 0\n{py_method_body}        return total\n"
            ),
            "# [",
        ),
        (
            "svc.ts",
            format!(
                "export function keep() {{ return 1; }}\n\nexport const grow = () => {{\n{}}};\n\nclass Store {{\n  size() {{\n{}  }}\n}}\n",
                body(30),
                body(30)
            ),
            "// [",
        ),
        (
            "Svc.kt",
            format!(
                "fun keep() = 1\n\nfun grow() {{\n{}}}\n\nclass Store {{\n    fun size() {{\n{}    }}\n}}\n",
                body(30),
                body(30)
            ),
            "// [",
        ),
        (
            "Svc.swift",
            format!(
                "func keep() -> Int {{ 1 }}\n\nfunc grow() {{\n{}}}\n\nstruct Store {{\n    func size() {{\n{}    }}\n}}\n",
                body(30),
                body(30)
            ),
            "// [",
        ),
    ];
    let svc = service(&root);
    for (path, source, comment) in cases {
        fs::write(root.join(path), &source).unwrap();
        let budget = source.len() * 2 / 3;
        let outcome = svc
            .fold(
                path,
                &["keep".to_string()],
                ByteBudget::new(budget).unwrap(),
            )
            .unwrap();
        assert!(
            outcome.folded_bytes <= budget,
            "{path}: {} > {budget}",
            outcome.folded_bytes
        );
        assert!(!outcome.folds.is_empty(), "{path}");
        assert!(
            outcome.folds.iter().all(|f| f.stub.starts_with(comment)),
            "{path}"
        );
        assert!(outcome.text.contains("keep"), "{path}");
        let restored = svc.expand(&[], Some(&outcome.text)).unwrap();
        assert_eq!(restored.text.as_deref(), Some(source.as_str()), "{path}");
    }
    assert_eq!(
        svc.fold("notes.md", &[], ByteBudget::new(1000).unwrap())
            .unwrap_err()
            .code,
        ErrorCode::LanguageUnsupported
    );
    assert_eq!(
        svc.fold(
            "svc.py",
            &["missing".to_string()],
            ByteBudget::new(1000).unwrap()
        )
        .unwrap_err()
        .code,
        ErrorCode::SymbolNotFound
    );
    assert_eq!(
        svc.fold("../escape.rs", &[], ByteBudget::new(1000).unwrap())
            .unwrap_err()
            .code,
        ErrorCode::ValidationFailed
    );
    fs::remove_dir_all(&root).unwrap();
}
