<p align="center">
  <img src="docs/assets/trakr-banner.svg" alt="Trakr — local code graph, reversible folding and offline dependency docs for coding agents" width="840">
</p>

<div align="center">

# Trakr

**One local binary that gives coding agents a ranked map of your repository, folds files to a byte budget without losing a byte, and reads lockfile-exact dependency docs — with zero network calls.**

[![Releases](https://img.shields.io/badge/release-view%20tags-111827?style=flat-square)](../../releases)
[![License Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-2563eb?style=flat-square)](LICENSE)
[![Notice](https://img.shields.io/badge/NOTICE-Apache%202.0%20%C2%A74-4f46e5?style=flat-square)](NOTICE)
[![Rust 2024](https://img.shields.io/badge/rust-2024%20edition-b7410e?style=flat-square)](sdk/Cargo.toml)
[![Languages](https://img.shields.io/badge/languages-Rust%20%C2%B7%20TS%20%C2%B7%20Python%20%C2%B7%20Kotlin%20%C2%B7%20Swift-059669?style=flat-square)](#-language--ecosystem-matrix)
[![MCP tools](https://img.shields.io/badge/MCP%20tools-8-7c3aed?style=flat-square)](#-mcp-tools)
[![Network](https://img.shields.io/badge/network-zero%20calls-0f766e?style=flat-square)](#-why-trakr)

[Why Trakr](#-why-trakr) · [How It Works](#-how-it-works) · [Quick Start](#-quick-start) · [MCP Tools](#-mcp-tools) · [Connect](#-connect-your-agent) · [Architecture](#-architecture) · [License](#-license--attribution)

</div>

---

## ◆ Why Trakr

> [!IMPORTANT]
> Nothing leaves the machine. Trakr makes no network request, calls no model provider and uploads no telemetry. Source, the symbol graph, folds, spilled output and dependency docs live in one SQLite file: `.trakr/index.db`.

- **Real syntax trees** — Tree-sitter grammars extract definitions, calls, imports, tests and doc comments for five languages; no regex heuristics.
- **Incremental by content hash** — unchanged files are skipped on every run; the whole engine re-indexes its own 170 source files in under 0.2 s cold.
- **Ranked, budgeted context** — Personalized PageRank over the call graph renders a repo map that never exceeds the byte budget you pass.
- **Reversible folding** — unrelated function bodies collapse into one-line stubs; `expand` restores them byte-exact and refuses with `FOLD_STALE` once the file changed.
- **Lockfile-exact dependency docs** — the version pinned in your lockfile is read from local caches only, so the API an agent sees is the API you build against.
- **Bounded tool output** — any MCP result over its byte limit is stored whole in an FTS5 spill table and replaced by a summary plus a searchable handle.

---

## ◆ How It Works

```mermaid
flowchart LR
    W["Walker<br/>.gitignore · .git · target · node_modules"] --> P["Tree-sitter<br/>Rust · TS · Python · Kotlin · Swift"]
    P --> DB[("SQLite<br/>graph + FTS5")]
    DB --> M["Repo map<br/>Personalized PageRank"]
    DB --> I["Impact<br/>git diff → blast radius → tests"]
    DB --> F["Fold / Expand<br/>byte-exact stubs"]
    L["Lockfiles + local caches"] --> D["Dependency docs<br/>public API only"]
    M & I & F & D --> B["CLI · stdio MCP<br/>spill over budget"]
```

```mermaid
sequenceDiagram
    participant A as Agent
    participant T as trakr mcp
    participant S as .trakr/index.db
    A->>T: initialize · tools/list
    A->>T: trakr_index
    T->>S: upsert changed files only
    A->>T: trakr_repo_map {focus_symbols, byte_budget}
    T-->>A: ranked signatures within budget
    A->>T: trakr_fold {path, symbols}
    T->>S: store original regions
    T-->>A: folded file with stub ids
    A->>T: trakr_expand {ids}
    T-->>A: original bytes, or FOLD_STALE
    A->>T: trakr_search {query} (large result)
    T->>S: spill full output to FTS5
    T-->>A: summary + spill_id
```

### ▸ Indexer

Walks the tree with nested `.gitignore` semantics and never follows symlinks. Each file is hashed; only changed files are parsed and written in a single transaction. Symbol names are also split into words, so `widget` finds `renderWidget`.

### ▸ Graph

Calls resolve by name, same-file definitions first. Descriptive identifiers weigh more than ubiquitous ones such as `len` or `new`, and weak edges leak rank back to teleportation instead of draining a node. `impact` maps diff hunks to the innermost changed symbols, walks reverse call edges to a depth, and selects tests by reachability and file naming.

### ▸ Folder

Targets and their direct neighbors (callees and callers in the file) stay verbatim. The largest unrelated bodies fold first until the file fits:

```rust
pub fn rank(&self, personalization: &[f64]) -> Vec<f64> { /* kept verbatim */ }
    // [trakr:fold 1c04d5214d2f · 63 lines · pub fn build(nodes: Vec<GraphNode>, references: Vec<RawReference>) -> SymbolGraph]
```

### ▸ Deps

Parses nine lockfile formats, locates the pinned version in local caches and extracts only public, non-test definitions with their doc comments, ranked by your query.

### ▸ Bridge

One binary serves the CLI and a newline-delimited JSON-RPC 2.0 MCP server on stdio. Logs go to stderr; stdout carries protocol messages only.

---

## ◆ Quick Start

### ▸ Build

```sh
cd sdk && cargo build --release
export PATH="$PWD/target/release:$PATH"
```

### ▸ Explore a repository

```sh
trakr index                                        # incremental; --force re-parses everything
trakr map --focus-symbol parse_document --budget 4000
trakr search render widget --language typescript
trakr impact --staged                              # or --unstaged, --diff main..HEAD
```

### ▸ Fold, expand, read dependency docs

```sh
trakr fold src/engine.rs --symbol run --budget 6000 > folded.rs
trakr expand --text-file folded.rs                 # byte-exact original, or FOLD_STALE
trakr deps                                         # every locked package
trakr deps rusqlite --query transaction --budget 4000
```

> [!NOTE]
> Every command accepts `--root <dir>` (default: nearest ancestor holding `.git`) and `--json` for the raw result. Exit codes: `0` success, `1` engine error with its code on stderr, `2` usage error.

---

## ◆ MCP Tools

| Tool                 | Key arguments                                              | Returns                                                     |
| :------------------- | :--------------------------------------------------------- | :---------------------------------------------------------- |
| `trakr_index`        | `force`                                                    | scanned, indexed, unchanged, removed, per-language totals   |
| `trakr_search`       | `query`, `limit`, `kind`, `language`                       | BM25-ranked symbols with signature and first doc line       |
| `trakr_repo_map`     | `focus_files`, `focus_symbols`, `byte_budget`              | ranked map text, `used_bytes` ≤ `byte_budget`               |
| `trakr_impact`       | `diff` (`worktree`, `staged`, `unstaged`, `A..B`), `depth` | changed and impacted symbols, affected tests with run hints |
| `trakr_fold`         | `path`, `symbols`, `byte_budget`                           | folded text, fold ids, `saved_bytes`                        |
| `trakr_expand`       | `ids` or `text`                                            | original regions or unspliced text; `FOLD_STALE` on drift   |
| `trakr_deps_docs`    | `package`, `version`, `ecosystem`, `query`, `byte_budget`  | locked package list, or ranked public API docs              |
| `trakr_spill_search` | `spill_id`, `page`, `query`, `limit`                       | one spill page, or FTS5 hits with snippets                  |

Every tool also accepts `max_bytes`, the inline limit before a result spills (default 24 KiB over MCP).

<details>
<summary><strong>Error codes</strong></summary>

| Code                        | Meaning                                                      |
| :-------------------------- | :----------------------------------------------------------- |
| `REPO_NOT_INDEXED`          | run `trakr_index` first                                      |
| `LANGUAGE_UNSUPPORTED`      | not one of the five languages                                |
| `PARSE_FAILED`              | the grammar produced no tree; previous rows are kept         |
| `SYMBOL_NOT_FOUND`          | no definition with that name                                 |
| `FOLD_NOT_FOUND`            | unknown fold id                                              |
| `FOLD_STALE`                | the file changed since it was folded                         |
| `BYTE_BUDGET_TOO_SMALL`     | the kept code alone exceeds the budget (minimum is reported) |
| `GIT_UNAVAILABLE`           | git is missing or the root is not a work tree                |
| `LOCKFILE_NOT_FOUND`        | no supported lockfile at the root                            |
| `LOCKFILE_UNSUPPORTED`      | the lockfile could not be read                               |
| `DEPENDENCY_SOURCE_MISSING` | the pinned version is not in any local cache (paths listed)  |
| `SPILL_NOT_FOUND`           | unknown spill id or page                                     |
| `MCP_TOOL_UNKNOWN`          | no tool with that name                                       |
| `HOST_NOT_DETECTED`         | `connect` found no agent host; name one with `--host`        |
| `VALIDATION_FAILED`         | malformed arguments                                          |
| `INTERNAL`                  | unexpected local failure                                     |

</details>

---

## ◆ Connect Your Agent

`trakr connect` writes project-scoped configs for every detected host and keeps the other servers in those files. Preview first with `--dry-run`; `trakr doctor` reports what is registered.

```sh
trakr connect --dry-run
trakr connect --host claude-code --host cursor --host codex
```

<details>
<summary><strong>Claude Code</strong> — <code>.mcp.json</code></summary>

```json
{
  "mcpServers": {
    "trakr": { "command": "/usr/local/bin/trakr", "args": ["mcp", "--root", "/path/to/repo"] }
  }
}
```

Or register it from the shell: `claude mcp add trakr -- trakr mcp --root "$PWD"`.

</details>

<details>
<summary><strong>Codex</strong> — <code>.codex/config.toml</code> or <code>~/.codex/config.toml</code></summary>

```toml
[mcp_servers.trakr]
command = "/usr/local/bin/trakr"
args = ["mcp", "--root", "/path/to/repo"]
```

</details>

<details>
<summary><strong>Cursor</strong> — <code>.cursor/mcp.json</code></summary>

```json
{
  "mcpServers": {
    "trakr": { "command": "/usr/local/bin/trakr", "args": ["mcp", "--root", "/path/to/repo"] }
  }
}
```

</details>

<details>
<summary><strong>DSH</strong> — a plugin entry in your profile YAML</summary>

```yaml
- id: mcp-trakr
  name: '@deepseek-ai/dsh-mcp-client'
  config:
    serverName: trakr
    transport: stdio
    command: /usr/local/bin/trakr
    args: ['mcp', '--root', '/path/to/repo']
```

</details>

<details>
<summary><strong>AGY</strong> — <code>~/.gemini/antigravity/mcp_config.json</code></summary>

```json
{
  "mcpServers": {
    "trakr": { "command": "/usr/local/bin/trakr", "args": ["mcp", "--root", "/path/to/repo"] }
  }
}
```

</details>

---

## ◆ Language & Ecosystem Matrix

| Language   | Extensions   | Extracted                                                             | Lockfiles                                         | Local sources read                                        |
| :--------- | :----------- | :-------------------------------------------------------------------- | :------------------------------------------------ | :-------------------------------------------------------- |
| Rust       | `.rs`        | fn, struct, enum, trait, impl, mod, const, `#[test]`, macro-arg calls | `Cargo.lock`                                      | `$CARGO_HOME/registry/src/*/<name>-<version>/`, `vendor/` |
| TypeScript | `.ts` `.tsx` | functions, arrow consts, classes, interfaces, `it`/`test` cases       | `package-lock.json`, `pnpm-lock.yaml`             | `node_modules/**/*.d.ts`, `@types/` fallback              |
| Python     | `.py` `.pyi` | functions, classes, methods, docstrings, pytest tests                 | `uv.lock`, `poetry.lock`, `requirements.txt` pins | `.venv/lib/python*/site-packages/` via `dist-info`        |
| Kotlin     | `.kt` `.kts` | classes, objects, interfaces, enums, functions, `@Test`               | `gradle.lockfile`, `gradle/libs.versions.toml`    | `$TRAKR_GRADLE_SOURCES`, `~/.gradle/caches/` unpacked     |
| Swift      | `.swift`     | struct, class, enum, extension, protocol, init, XCTest, `@Test`       | `Package.resolved`                                | `.build/checkouts/<identity>/Sources/`                    |

Override cache locations with `TRAKR_CARGO_HOME`, `TRAKR_GRADLE_HOME` and `TRAKR_GRADLE_SOURCES`; `VIRTUAL_ENV` is honored for Python.

---

## ◆ Architecture

Each module is a strict four-layer crate set. Dependencies only point inward: presentation → application → domain ← infrastructure. The binary in `sdk/src/` is the one composition root.

```text
.
├── contracts/                       # wire contract, std only
│   └── crates/shared/api/domain/    # JSON codec · error registry · tool catalog · byte budgets
├── sdk/
│   ├── src/                         # composition root: the `trakr` binary
│   ├── tests/e2e.rs                 # CLI + stdio MCP end-to-end
│   └── crates/
│       ├── indexer/{domain,application,infrastructure}   # walker · Tree-sitter · SQLite FTS5
│       ├── graph/{domain,application,infrastructure}     # PageRank · blast radius · git diff
│       ├── folder/{domain,application,infrastructure}    # fold plan · splice · fold store
│       ├── deps/{domain,application,infrastructure}      # 9 lockfile parsers · cache lookup
│       └── bridge/{domain,application,infrastructure,presentation}  # engine · spill · CLI · MCP
└── docs/assets/                     # banner
```

> [!NOTE]
> `contracts/` and every `domain`, `application` and `presentation` crate depend on the standard library alone. Third-party crates — `tree-sitter`, its five grammars and `rusqlite` with bundled SQLite — appear only in `infrastructure` crates.

<details open>
<summary><strong>Verify the workspace</strong></summary>

```sh
(cd contracts && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace)
(cd sdk && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace)
```

</details>

---

## ◆ Contributing & Security

- **Contributing** — See [CONTRIBUTING.md](CONTRIBUTING.md) for Conventional Commits and the pull-request checks.
- **Security** — See [SECURITY.md](SECURITY.md) for private vulnerability reporting.

---

## ◆ License & Attribution

> [!NOTE]
> **Apache License 2.0 + NOTICE** — Forks and derivative works must preserve the copyright, license and attribution notices in **[NOTICE](NOTICE)** per Apache License 2.0 §4(b), §4(c) and §4(d).

Trakr is licensed under the **[Apache License, Version 2.0](LICENSE)**. See **[NOTICE](NOTICE)** for full attribution terms.

---

<p align="center"><sub>Trakr · Crafted by Rusty · Apache-2.0</sub></p>
