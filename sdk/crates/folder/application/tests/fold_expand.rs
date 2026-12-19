//! Real AST folding, byte-exact expand, persisted folds and stale detection.

use std::fs;
use std::path::{Path, PathBuf};

use folder_application::FoldApplicationService;
use folder_infrastructure::{AstFoldRegionAdapter, FsWorkspaceAdapter, SqliteFoldRepository};
use shared_api_domain::identity::FOLD_TAG;
use shared_api_domain::{ByteBudget, ErrorCode};

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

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

fn service(root: &Path) -> FoldApplicationService {
    FoldApplicationService::new(
        Box::new(AstFoldRegionAdapter::new()),
        Box::new(FsWorkspaceAdapter::new(root)),
        Box::new(SqliteFoldRepository::open(root).unwrap()),
    )
}

fn body(lines: usize) -> String {
    (0..lines)
        .map(|i| format!("    let value_{i} = {i} * 2;\n"))
        .collect()
}

fn rust_source() -> String {
    format!(
        "pub fn target() -> u32 {{\n    helper()\n}}\n\nfn helper() -> u32 {{\n{}    1\n}}\n\nfn unrelated_one() {{\n{}}}\n\nfn unrelated_two() {{\n{}}}\n\npub struct Cache;\n\nimpl Cache {{\n    pub fn warm(&self) {{\n{}    }}\n}}\n",
        body(6),
        body(30),
        body(20),
        body(25)
    )
}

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
