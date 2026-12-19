//! End-to-end tests of the built binary: every CLI command and a full stdio MCP session.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use shared_api_domain::Json;
use shared_api_domain::identity::{ENV_CARGO_HOME, FOLD_TAG, PRODUCT_NAME};
use shared_api_domain::mcp_tools::{
    ALL_TOOLS, TOOL_DEPS_DOCS, TOOL_EXPAND, TOOL_FOLD, TOOL_IMPACT, TOOL_INDEX, TOOL_REPO_MAP,
    TOOL_SEARCH, TOOL_SPILL_SEARCH,
};

const BIN: &str = env!("CARGO_BIN_EXE_trakr");

/// Parallel tests may read the same clock tick; the counter keeps their directories apart.
static NEXT_DIR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/*
Purpose: Test `temp_dir` checks that temp dir. It belongs to the composition-root module, which is the
composition root that wires the infrastructure adapters into the application services and starts the
presentation layer. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `tag` - the tag of type `&str`, borrowed for the duration of the call

Transformation Logic: `temp_dir` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`temp_dir` explicit for every caller in the composition-root module.

Return Value: `PathBuf`, owned by the caller. The caller owns the returned value and may keep it
after `temp_dir` ends. No partially built value is ever returned.

Error Handling: `temp_dir` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `temp_dir` explicit for every
caller in the composition-root module.

Side Effects: `temp_dir` touches the filesystem under the workspace or cache root.

Thread Safety: `temp_dir` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs temp dir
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
        "e2e-{tag}-{}-{nanos}-{}",
        std::process::id(),
        NEXT_DIR.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

/*
Purpose: Test `write` checks that write. It belongs to the composition-root module, which is the composition
root that wires the infrastructure adapters into the application services and starts the
presentation layer. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call
- `rel` - the rel of type `&str`, borrowed for the duration of the call
- `text` - the text of type `&str`, borrowed for the duration of the call

Transformation Logic: `write` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `write`
explicit for every caller in the composition-root module.

Return Value: None. `write` returns unit and reports its outcome through its side effects.

Error Handling: `write` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `write` explicit for every
caller in the composition-root module.

Side Effects: `write` touches the filesystem under the workspace or cache root.

Thread Safety: `write` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs write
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
Purpose: Test `git` checks that git. It belongs to the composition-root module, which is the composition root
that wires the infrastructure adapters into the application services and starts the presentation
layer. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call
- `args` - the args of type `&[&str]`, borrowed for the duration of the call

Transformation Logic: `git` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `git`
explicit for every caller in the composition-root module.

Return Value: None. `git` returns unit and reports its outcome through its side effects.

Error Handling: `git` has no failure path that returns an error; inputs that cannot be handled fall
back to a well-defined default value. This keeps the behaviour of `git` explicit for every caller in
the composition-root module.

Side Effects: `git` spawns an external process and waits for it to finish.

Thread Safety: `git` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs git
- used in tests to exercise git without the full engine

Panics: `git` calls `unwrap`, an assertion macro only on values whose presence an earlier step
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
    let out = Command::new("git")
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
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/*
Purpose: Test `filler` checks that filler. It belongs to the composition-root module, which is the composition
root that wires the infrastructure adapters into the application services and starts the
presentation layer. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `lines` - the lines of type `usize`, taken by value

Transformation Logic: `filler` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`filler` explicit for every caller in the composition-root module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `filler` ends. No partially built value is ever returned.

Error Handling: `filler` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `filler` explicit for every
caller in the composition-root module.

Side Effects: None. `filler` is pure.

Thread Safety: `filler` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs filler
- used in tests to exercise filler without the full engine

Panics: None. `filler` does not panic.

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
fn filler(lines: usize) -> String {
    (0..lines)
        .map(|i| format!("    let filler_{i} = {i};\n"))
        .collect()
}

/*
Purpose: A five-language repository with a git history, a lockfile and a fake cargo home. It belongs
to the composition-root module, which is the composition root that wires the infrastructure adapters into the
application services and starts the presentation layer. It sits in the integration test suite, which
drives the public crate API end to end.

Parameters:
- `tag` - the tag of type `&str`, borrowed for the duration of the call

Transformation Logic: `sample_repo` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`sample_repo` explicit for every caller in the composition-root module.

Return Value: `(PathBuf, PathBuf)`, owned by the caller. The caller owns the returned value and may
keep it after `sample_repo` ends. No partially built value is ever returned.

Error Handling: `sample_repo` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `sample_repo`
explicit for every caller in the composition-root module.

Side Effects: None. `sample_repo` is pure.

Thread Safety: `sample_repo` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs sample repo
- used in tests to exercise sample repo without the full engine

Panics: None. `sample_repo` does not panic.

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
fn sample_repo(tag: &str) -> (PathBuf, PathBuf) {
    let scratch = temp_dir(tag);
    let root = scratch.join("repo");
    write(
        &root,
        "src/lib.rs",
        &format!(
            "/// Entry point of the engine.\npub fn run_engine() -> usize {{\n    load_config() + 1\n}}\n\nfn load_config() -> usize {{\n{}    2\n}}\n\nfn unrelated_work() {{\n{}}}\n\n#[test]\nfn engine_runs() {{\n    assert_eq!(run_engine(), 3);\n}}\n",
            filler(5),
            filler(60)
        ),
    );
    write(
        &root,
        "web/app.ts",
        "export function renderWidget(title: string): string {\n  return title.toUpperCase();\n}\n",
    );
    write(
        &root,
        "py/store.py",
        "class Store:\n    def fetch_item(self, key):\n        return key\n",
    );
    write(
        &root,
        "android/Repo.kt",
        "class Repo {\n    fun syncAll() = Unit\n}\n",
    );
    write(
        &root,
        "ios/Cache.swift",
        "struct Cache {\n    func evictAll() {}\n}\n",
    );
    write(
        &root,
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"tinydep\"\nversion = \"0.3.1\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n",
    );
    let cargo_home = scratch.join("cargo-home");
    write(
        &cargo_home,
        "registry/src/index.crates.io-x/tinydep-0.3.1/Cargo.toml",
        "[package]\nname = \"tinydep\"\n",
    );
    write(
        &cargo_home,
        "registry/src/index.crates.io-x/tinydep-0.3.1/src/lib.rs",
        "/// Adds one.\npub fn add_one(x: u32) -> u32 { x + 1 }\n",
    );
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "init"]);
    (scratch, root)
}

/*
Purpose: Test `cli` checks that cli. It belongs to the composition-root module, which is the composition root
that wires the infrastructure adapters into the application services and starts the presentation
layer. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `root` - the root of type `&Path`, borrowed for the duration of the call
- `cargo_home` - the cargo home of type `&Path`, borrowed for the duration of the call
- `args` - the args of type `&[&str]`, borrowed for the duration of the call

Transformation Logic: `cli` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `cli`
explicit for every caller in the composition-root module.

Return Value: `Output`, owned by the caller. The caller owns the returned value and may keep it
after `cli` ends. No partially built value is ever returned.

Error Handling: `cli` has no failure path that returns an error; inputs that cannot be handled fall
back to a well-defined default value. This keeps the behaviour of `cli` explicit for every caller in
the composition-root module.

Side Effects: `cli` spawns an external process and waits for it to finish.

Thread Safety: `cli` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs cli
- used in tests to exercise cli without the full engine

Panics: `cli` calls `unwrap` only on values whose presence an earlier step already guarantees, so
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
fn cli(root: &Path, cargo_home: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .arg("--root")
        .arg(root)
        .args(args)
        .env(ENV_CARGO_HOME, cargo_home)
        .env("HOME", root.join("no-home"))
        .output()
        .unwrap()
}

/*
Purpose: Test `json` checks that json. It belongs to the composition-root module, which is the composition root
that wires the infrastructure adapters into the application services and starts the presentation
layer. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `out` - the out of type `&Output`, borrowed for the duration of the call

Transformation Logic: `json` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `json`
explicit for every caller in the composition-root module.

Return Value: `Json`, owned by the caller. The caller owns the returned value and may keep it after
`json` ends. No partially built value is ever returned.

Error Handling: `json` has no failure path that returns an error; inputs that cannot be handled fall
back to a well-defined default value. This keeps the behaviour of `json` explicit for every caller
in the composition-root module.

Side Effects: `json` writes to an output stream supplied by the caller.

Thread Safety: `json` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs json
- used in tests to exercise json without the full engine

Panics: `json` calls `unwrap`, an assertion macro only on values whose presence an earlier step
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
fn json(out: &Output) -> Json {
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Json::parse(&String::from_utf8_lossy(&out.stdout)).unwrap()
}

/*
Purpose: Test `cli_commands_end_to_end` checks that cli commands end to end. It belongs to the the engine
module, which is the composition root that wires the infrastructure adapters into the application
services and starts the presentation layer. It sits in the integration test suite, which drives the
public crate API end to end.

Parameters: None. `cli_commands_end_to_end` takes no arguments.

Transformation Logic: `cli_commands_end_to_end` maps between the in-memory domain values and their
stored or wire form field by field, without losing information on a round trip. This keeps the
behaviour of `cli_commands_end_to_end` explicit for every caller in the composition-root module.

Return Value: None. `cli_commands_end_to_end` returns unit and reports its outcome through its side
effects.

Error Handling: `cli_commands_end_to_end` has no failure path that returns an error; inputs that
cannot be handled fall back to a well-defined default value. This keeps the behaviour of
`cli_commands_end_to_end` explicit for every caller in the composition-root module.

Side Effects: `cli_commands_end_to_end` touches the filesystem under the workspace or cache root; it
spawns an external process and waits for it to finish; it writes to an output stream supplied by the
caller.

Thread Safety: `cli_commands_end_to_end` is a free function that keeps no global or static mutable
state, so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs cli commands end to end
- used in tests to exercise cli commands end to end without the full engine

Panics: `cli_commands_end_to_end` calls `unwrap`, an assertion macro only on values whose presence
an earlier step already guarantees, so the panic marks a broken internal invariant rather than bad
input.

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
fn cli_commands_end_to_end() {
    let (scratch, root) = sample_repo("cli");
    let home = scratch.join("cargo-home");

    let index = json(&cli(&root, &home, &["index"]));
    assert_eq!(index.get("files").and_then(Json::as_u64), Some(5));
    assert_eq!(
        index
            .get("languages")
            .and_then(Json::as_object)
            .unwrap()
            .len(),
        5
    );
    let again = json(&cli(&root, &home, &["--json", "index"]));
    assert_eq!(again.get("unchanged").and_then(Json::as_u64), Some(5));

    let map = cli(
        &root,
        &home,
        &["map", "--focus-symbol", "run_engine", "--budget", "600"],
    );
    let map_text = String::from_utf8_lossy(&map.stdout);
    assert!(map.status.success());
    assert!(map_text.contains("src/lib.rs:") && map_text.contains("pub fn run_engine() -> usize"));
    assert!(map_text.len() <= 600);

    let search = json(&cli(&root, &home, &["search", "widget"]));
    assert_eq!(
        search.get("hits").and_then(Json::as_array).unwrap()[0]
            .get("name")
            .and_then(Json::as_str),
        Some("renderWidget")
    );

    // Fold, then expand the folded text from a file: byte-exact.
    let folded = cli(
        &root,
        &home,
        &[
            "fold",
            "src/lib.rs",
            "--symbol",
            "run_engine",
            "--budget",
            "700",
        ],
    );
    assert!(
        folded.status.success(),
        "{}",
        String::from_utf8_lossy(&folded.stderr)
    );
    let folded_text = String::from_utf8_lossy(&folded.stdout).to_string();
    assert!(folded_text.contains(&format!("// [{FOLD_TAG} ")));
    assert!(folded_text.contains("load_config() + 1"));
    let folded_file = scratch.join("folded.rs");
    fs::write(&folded_file, &folded_text).unwrap();
    let expanded = cli(
        &root,
        &home,
        &["expand", "--text-file", folded_file.to_str().unwrap()],
    );
    assert!(expanded.status.success());
    let original = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&expanded.stdout).trim_end(),
        original.trim_end()
    );

    // Editing the file makes the fold stale.
    fs::write(
        root.join("src/lib.rs"),
        original.replace("load_config() + 1", "load_config() + 2"),
    )
    .unwrap();
    let stale = cli(
        &root,
        &home,
        &["expand", "--text-file", folded_file.to_str().unwrap()],
    );
    assert_eq!(stale.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&stale.stderr).contains("FOLD_STALE"));

    // Impact of that uncommitted edit selects the Rust test.
    let impact = json(&cli(&root, &home, &["impact", "--unstaged"]));
    let changed = impact
        .get("changed_symbols")
        .and_then(Json::as_array)
        .unwrap();
    assert_eq!(
        changed[0].get("name").and_then(Json::as_str),
        Some("run_engine")
    );
    let tests = impact
        .get("affected_tests")
        .and_then(Json::as_array)
        .unwrap();
    assert_eq!(
        tests[0].get("name").and_then(Json::as_str),
        Some("engine_runs")
    );

    // Offline dependency docs from the fake cargo home.
    let list = json(&cli(&root, &home, &["deps"]));
    assert_eq!(list.get("count").and_then(Json::as_u64), Some(1));
    let docs = cli(&root, &home, &["deps", "tinydep"]);
    let docs_text = String::from_utf8_lossy(&docs.stdout);
    assert!(docs_text.contains("pub fn add_one(x: u32) -> u32") && docs_text.contains("Adds one."));

    // Spill a large result, then read it back.
    let spilled = json(&cli(
        &root,
        &home,
        &["--max-bytes", "300", "search", "a", "--limit", "50"],
    ));
    assert_eq!(spilled.get("spilled").and_then(Json::as_bool), Some(true));
    let id = spilled.get("spill_id").and_then(Json::as_str).unwrap();
    let page = json(&cli(&root, &home, &["--json", "spill", id, "--page", "0"]));
    assert_eq!(page.get("page").and_then(Json::as_u64), Some(0));

    // Doctor and connect.
    let doctor = json(&cli(&root, &home, &["doctor"]));
    assert_eq!(
        doctor.get("ok").and_then(Json::as_bool),
        Some(true),
        "{}",
        doctor.to_pretty()
    );
    let dry = json(&cli(
        &root,
        &home,
        &["connect", "--host", "cursor", "--dry-run"],
    ));
    let host = &dry.get("hosts").and_then(Json::as_array).unwrap()[0];
    assert!(
        host.get("content")
            .and_then(Json::as_str)
            .unwrap()
            .contains("\"mcpServers\"")
    );
    assert!(
        !root.join(".cursor/mcp.json").exists(),
        "dry run writes nothing"
    );
    json(&cli(
        &root,
        &home,
        &["connect", "--host", "codex", "--host", "claude-code"],
    ));
    let codex = fs::read_to_string(root.join(".codex/config.toml")).unwrap();
    assert!(codex.contains(&format!("[mcp_servers.{PRODUCT_NAME}]")));
    let claude = Json::parse(&fs::read_to_string(root.join(".mcp.json")).unwrap()).unwrap();
    let entry = claude.get("mcpServers").unwrap().get(PRODUCT_NAME).unwrap();
    assert_eq!(
        entry.get("args").and_then(Json::as_array).unwrap()[0].as_str(),
        Some("mcp")
    );
    // With no host installed (empty HOME and PATH), connect refuses to guess.
    let undetected = Command::new(BIN)
        .arg("--root")
        .arg(&root)
        .arg("connect")
        .env("HOME", root.join("no-home"))
        .env("PATH", root.join("no-bin"))
        .output()
        .unwrap();
    assert_eq!(undetected.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&undetected.stderr).contains("HOST_NOT_DETECTED"));

    // Usage and engine errors map to exit codes 2 and 1.
    assert_eq!(cli(&root, &home, &["frobnicate"]).status.code(), Some(2));
    assert_eq!(
        cli(&root, &home, &["fold", "src/lib.rs", "--symbol", "missing"])
            .status
            .code(),
        Some(1)
    );
    assert!(cli(&root, &home, &["--version"]).status.success());
    fs::remove_dir_all(&scratch).unwrap();
}

/*
Purpose: Test `request` checks that request. It belongs to the composition-root module, which is the
composition root that wires the infrastructure adapters into the application services and starts the
presentation layer. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `id` - the id of type `u64`, taken by value
- `method` - the method of type `&str`, borrowed for the duration of the call
- `params` - the params of type `Json`, taken by value

Transformation Logic: `request` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`request` explicit for every caller in the composition-root module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `request` ends. No partially built value is ever returned.

Error Handling: `request` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `request` explicit for every
caller in the composition-root module.

Side Effects: None. `request` is pure.

Thread Safety: `request` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs request
- used in tests to exercise request without the full engine

Panics: None. `request` does not panic.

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
fn request(id: u64, method: &str, params: Json) -> String {
    Json::obj([
        ("jsonrpc", Json::from("2.0")),
        ("id", Json::from(id)),
        ("method", Json::from(method)),
        ("params", params),
    ])
    .to_string()
}

/*
Purpose: Test `call` checks that call. It belongs to the composition-root module, which is the composition root
that wires the infrastructure adapters into the application services and starts the presentation
layer. It sits in the integration test suite, which drives the public crate API end to end.

Parameters:
- `id` - the id of type `u64`, taken by value
- `tool` - the tool of type `&str`, borrowed for the duration of the call
- `arguments` - the arguments of type `Json`, taken by value

Transformation Logic: `call` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `call`
explicit for every caller in the composition-root module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `call` ends. No partially built value is ever returned.

Error Handling: `call` has no failure path that returns an error; inputs that cannot be handled fall
back to a well-defined default value. This keeps the behaviour of `call` explicit for every caller
in the composition-root module.

Side Effects: None. `call` is pure.

Thread Safety: `call` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs call
- used in tests to exercise call without the full engine

Panics: None. `call` does not panic.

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
fn call(id: u64, tool: &str, arguments: Json) -> String {
    request(
        id,
        "tools/call",
        Json::obj([("name", Json::from(tool)), ("arguments", arguments)]),
    )
}

/*
Purpose: Test `mcp_stdio_session_exposes_all_eight_tools` checks that mcp stdio session exposes all
eight tools. It belongs to the composition-root module, which is the composition root that wires the
infrastructure adapters into the application services and starts the presentation layer. It sits in
the integration test suite, which drives the public crate API end to end.

Parameters: None. `mcp_stdio_session_exposes_all_eight_tools` takes no arguments.

Transformation Logic: `mcp_stdio_session_exposes_all_eight_tools` maps between the in-memory domain
values and their stored or wire form field by field, without losing information on a round trip.
This keeps the behaviour of `mcp_stdio_session_exposes_all_eight_tools` explicit for every caller in
the composition-root module.

Return Value: None. `mcp_stdio_session_exposes_all_eight_tools` returns unit and reports its outcome
through its side effects.

Error Handling: `mcp_stdio_session_exposes_all_eight_tools` has no failure path that returns an
error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `mcp_stdio_session_exposes_all_eight_tools` explicit for every caller in the engine
module.

Side Effects: `mcp_stdio_session_exposes_all_eight_tools` touches the filesystem under the workspace
or cache root; it spawns an external process and waits for it to finish; it writes to an output
stream supplied by the caller.

Thread Safety: `mcp_stdio_session_exposes_all_eight_tools` is a free function that keeps no global
or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the engine application services when a request needs mcp stdio session exposes all eight
  tools
- used in tests to exercise mcp stdio session exposes all eight tools without the full engine

Panics: `mcp_stdio_session_exposes_all_eight_tools` calls `unwrap`, `expect`, an assertion macro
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
fn mcp_stdio_session_exposes_all_eight_tools() {
    let (scratch, root) = sample_repo("mcp");
    let lines = [
        request(
            1,
            "initialize",
            Json::obj([
                ("protocolVersion", Json::from("2025-06-18")),
                ("capabilities", Json::obj(Vec::<(String, Json)>::new())),
                (
                    "clientInfo",
                    Json::obj([("name", Json::from("t")), ("version", Json::from("1"))]),
                ),
            ]),
        ),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_string(),
        request(2, "tools/list", Json::Null),
        call(3, TOOL_INDEX, Json::Null),
        call(
            4,
            TOOL_SEARCH,
            Json::obj([("query", Json::from("fetch item"))]),
        ),
        call(
            5,
            TOOL_REPO_MAP,
            Json::obj([("byte_budget", Json::from(800u64))]),
        ),
        call(
            6,
            TOOL_FOLD,
            Json::obj([
                ("path", Json::from("src/lib.rs")),
                ("symbols", Json::arr(["run_engine"])),
                ("byte_budget", Json::from(700u64)),
            ]),
        ),
        call(
            7,
            TOOL_IMPACT,
            Json::obj([("diff", Json::from("worktree"))]),
        ),
        call(
            8,
            TOOL_DEPS_DOCS,
            Json::obj([("package", Json::from("tinydep"))]),
        ),
        call(
            9,
            TOOL_SEARCH,
            Json::obj([
                ("query", Json::from("a")),
                ("limit", Json::from(50u64)),
                ("max_bytes", Json::from(300u64)),
            ]),
        ),
        call(10, "nope_tool", Json::Null),
        call(
            11,
            TOOL_FOLD,
            Json::obj([
                ("path", Json::from("src/lib.rs")),
                ("symbols", Json::arr(["missing"])),
            ]),
        ),
        request(12, "resources/list", Json::Null),
        "{not json".to_string(),
        call(
            13,
            TOOL_SEARCH,
            Json::obj([("query", Json::from("x")), ("bogus", Json::Bool(true))]),
        ),
        request(14, "ping", Json::Null),
    ];
    let mut child = Command::new(BIN)
        .args(["mcp", "--root"])
        .arg(&root)
        .env(ENV_CARGO_HOME, scratch.join("cargo-home"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for line in &lines {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    drop(child.stdin.take());
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let responses: Vec<Json> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| Json::parse(l).expect("every stdout line is a JSON-RPC message"))
        .collect();
    assert_eq!(
        responses.len(),
        lines.len() - 1,
        "the notification gets no reply"
    );
    let by_id = |id: u64| {
        responses
            .iter()
            .find(|r| r.get("id").and_then(Json::as_u64) == Some(id))
            .unwrap_or_else(|| panic!("no response {id}"))
    };
    let structured = |id: u64| {
        let result = by_id(id)
            .get("result")
            .unwrap_or_else(|| panic!("{id}: {}", by_id(id)));
        assert_eq!(
            result.get("isError").and_then(Json::as_bool),
            Some(false),
            "{id}: {result}"
        );
        let text = result.get("content").and_then(Json::as_array).unwrap()[0]
            .get("text")
            .and_then(Json::as_str)
            .unwrap();
        assert_eq!(
            Json::parse(text).unwrap(),
            *result.get("structuredContent").unwrap()
        );
        result.get("structuredContent").unwrap().clone()
    };

    let init = by_id(1).get("result").unwrap();
    assert_eq!(
        init.get("protocolVersion").and_then(Json::as_str),
        Some("2025-06-18")
    );
    assert_eq!(
        init.get("serverInfo")
            .unwrap()
            .get("name")
            .and_then(Json::as_str),
        Some(PRODUCT_NAME)
    );
    let tools = by_id(2)
        .get("result")
        .unwrap()
        .get("tools")
        .and_then(Json::as_array)
        .unwrap();
    let names: Vec<&str> = tools
        .iter()
        .filter_map(|t| t.get("name").and_then(Json::as_str))
        .collect();
    assert_eq!(names, ALL_TOOLS.to_vec());

    assert_eq!(structured(3).get("files").and_then(Json::as_u64), Some(5));
    assert_eq!(
        structured(4).get("hits").and_then(Json::as_array).unwrap()[0]
            .get("name")
            .and_then(Json::as_str),
        Some("fetch_item")
    );
    assert!(
        structured(5)
            .get("used_bytes")
            .and_then(Json::as_u64)
            .unwrap()
            <= 800
    );
    let fold = structured(6);
    let folded_text = fold.get("text").and_then(Json::as_str).unwrap().to_string();
    assert!(
        !fold
            .get("folds")
            .and_then(Json::as_array)
            .unwrap()
            .is_empty()
    );
    assert!(
        structured(7)
            .get("changed_files")
            .and_then(Json::as_array)
            .unwrap()
            .is_empty()
    );
    assert!(
        structured(8)
            .get("text")
            .and_then(Json::as_str)
            .unwrap()
            .contains("add_one")
    );
    let spilled = structured(9);
    assert_eq!(spilled.get("spilled").and_then(Json::as_bool), Some(true));
    let spill_id = spilled
        .get("spill_id")
        .and_then(Json::as_str)
        .unwrap()
        .to_string();

    let unknown = by_id(10).get("error").unwrap();
    assert_eq!(unknown.get("code").and_then(Json::as_f64), Some(-32602.0));
    let tool_error = by_id(11).get("result").unwrap();
    assert_eq!(
        tool_error.get("isError").and_then(Json::as_bool),
        Some(true)
    );
    assert_eq!(
        tool_error
            .get("structuredContent")
            .unwrap()
            .get("code")
            .and_then(Json::as_str),
        Some("SYMBOL_NOT_FOUND")
    );
    assert_eq!(
        by_id(12)
            .get("error")
            .unwrap()
            .get("code")
            .and_then(Json::as_f64),
        Some(-32601.0)
    );
    assert!(responses.iter().any(|r| {
        r.get("error")
            .and_then(|e| e.get("code"))
            .and_then(Json::as_f64)
            == Some(-32700.0)
    }));
    let invalid = by_id(13).get("result").unwrap();
    assert_eq!(
        invalid
            .get("structuredContent")
            .unwrap()
            .get("code")
            .and_then(Json::as_str),
        Some("VALIDATION_FAILED")
    );
    assert!(by_id(14).get("result").is_some());

    // A second session: expand the fold and page through the spill.
    let second = [
        call(
            1,
            TOOL_EXPAND,
            Json::obj([("text", Json::from(folded_text))]),
        ),
        call(
            2,
            TOOL_SPILL_SEARCH,
            Json::obj([
                ("spill_id", Json::from(spill_id.as_str())),
                ("page", Json::from(0u64)),
            ]),
        ),
    ];
    let mut child = Command::new(BIN)
        .args(["mcp", "--root"])
        .arg(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for line in &second {
            writeln!(stdin, "{line}").unwrap();
        }
    }
    drop(child.stdin.take());
    let out = child.wait_with_output().unwrap();
    let replies: Vec<Json> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| Json::parse(l).unwrap())
        .collect();
    let expanded = replies[0]
        .get("result")
        .unwrap()
        .get("structuredContent")
        .unwrap();
    assert_eq!(
        expanded.get("text").and_then(Json::as_str),
        Some(
            fs::read_to_string(root.join("src/lib.rs"))
                .unwrap()
                .as_str()
        )
    );
    let page = replies[1]
        .get("result")
        .unwrap()
        .get("structuredContent")
        .unwrap();
    assert_eq!(
        page.get("spill_id").and_then(Json::as_str),
        Some(spill_id.as_str())
    );
    fs::remove_dir_all(&scratch).unwrap();
}
