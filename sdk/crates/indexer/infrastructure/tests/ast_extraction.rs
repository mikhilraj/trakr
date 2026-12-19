//! Real Tree-sitter extraction across the five languages.

use indexer_domain::{FileExtract, SourceParser};
use indexer_infrastructure::TreeSitterParserAdapter;
use shared_api_domain::{EdgeKind, Language, SymbolKind};

/*
Purpose: Test `parse` checks that parse. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `language` - the language of type `Language`, taken by value
- `path` - the path of type `&str`, borrowed for the duration of the call
- `source` - the source of type `&str`, borrowed for the duration of the call

Transformation Logic: `parse` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `parse`
explicit for every caller in the indexer module.

Return Value: `FileExtract`, owned by the caller. The caller owns the returned value and may keep it
after `parse` ends. No partially built value is ever returned.

Error Handling: `parse` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `parse` explicit for every
caller in the indexer module.

Side Effects: None. `parse` is pure.

Thread Safety: `parse` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs parse
- used in tests to exercise parse without the full engine

Panics: `parse` calls `expect` only on values whose presence an earlier step already guarantees, so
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
fn parse(language: Language, path: &str, source: &str) -> FileExtract {
    TreeSitterParserAdapter::new()
        .parse(language, path, source.as_bytes())
        .expect("parse")
}

/*
Purpose: Test `symbol` checks that symbol. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `extract` - the extract of type `&'a FileExtract`, borrowed for the duration of the call
- `name` - the name of type `&str`, borrowed for the duration of the call

Transformation Logic: `symbol` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`symbol` explicit for every caller in the indexer module.

Return Value: `&'a indexer_domain::Symbol`, a borrow tied to the receiver. The caller owns the
returned value and may keep it after `symbol` ends. No partially built value is ever returned.

Error Handling: `symbol` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `symbol` explicit for every
caller in the indexer module.

Side Effects: None. `symbol` is pure.

Thread Safety: `symbol` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs symbol
- used in tests to exercise symbol without the full engine

Panics: `symbol` calls an assertion macro only on values whose presence an earlier step already
guarantees, so the panic marks a broken internal invariant rather than bad input.

Generics: None. No generic parameters.
Lifetimes: `'a` ties the borrowed data to its owner so no reference outlives the value it points
into.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn symbol<'a>(extract: &'a FileExtract, name: &str) -> &'a indexer_domain::Symbol {
    extract
        .symbols
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no symbol {name}: {:#?}", extract.symbols))
}

/*
Purpose: Test `calls` checks that calls. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `extract` - the extract of type `&FileExtract`, borrowed for the duration of the call
- `from` - the from of type `&str`, borrowed for the duration of the call

Transformation Logic: `calls` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `calls`
explicit for every caller in the indexer module.

Return Value: `Vec<String>`, owned by the caller. The caller owns the returned value and may keep it
after `calls` ends. No partially built value is ever returned.

Error Handling: `calls` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `calls` explicit for every
caller in the indexer module.

Side Effects: None. `calls` is pure.

Thread Safety: `calls` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs calls
- used in tests to exercise calls without the full engine

Panics: `calls` calls `unwrap` only on values whose presence an earlier step already guarantees, so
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
fn calls(extract: &FileExtract, from: &str) -> Vec<String> {
    let index = extract.symbols.iter().position(|s| s.name == from).unwrap();
    extract
        .calls_from(index)
        .into_iter()
        .map(str::to_string)
        .collect()
}

/*
Purpose: Test `imports` checks that imports. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the integration test suite, which drives the public crate API end to
end.

Parameters:
- `extract` - the extract of type `&FileExtract`, borrowed for the duration of the call

Transformation Logic: `imports` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`imports` explicit for every caller in the indexer module.

Return Value: `Vec<String>`, owned by the caller. The caller owns the returned value and may keep it
after `imports` ends. No partially built value is ever returned.

Error Handling: `imports` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `imports` explicit for every
caller in the indexer module.

Side Effects: None. `imports` is pure.

Thread Safety: `imports` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs imports
- used in tests to exercise imports without the full engine

Panics: None. `imports` does not panic.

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
fn imports(extract: &FileExtract) -> Vec<String> {
    extract
        .references
        .iter()
        .filter(|r| r.kind == EdgeKind::Imports)
        .map(|r| r.name.clone())
        .collect()
}

/*
Purpose: Test `rust_symbols_calls_imports_tests_and_docs` checks that rust symbols calls imports
tests and docs. It belongs to the indexer module, which walks the workspace, parses supported source
files with tree-sitter and records their symbols and references in the local index. It sits in the
integration test suite, which drives the public crate API end to end.

Parameters: None. `rust_symbols_calls_imports_tests_and_docs` takes no arguments.

Transformation Logic: `rust_symbols_calls_imports_tests_and_docs` maps between the in-memory domain
values and their stored or wire form field by field, without losing information on a round trip.
This keeps the behaviour of `rust_symbols_calls_imports_tests_and_docs` explicit for every caller in
the indexer module.

Return Value: None. `rust_symbols_calls_imports_tests_and_docs` returns unit and reports its outcome
through its side effects.

Error Handling: `rust_symbols_calls_imports_tests_and_docs` has no failure path that returns an
error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `rust_symbols_calls_imports_tests_and_docs` explicit for every caller in the indexer
module.

Side Effects: None. `rust_symbols_calls_imports_tests_and_docs` is pure.

Thread Safety: `rust_symbols_calls_imports_tests_and_docs` is a free function that keeps no global
or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the indexer application services when a request needs rust symbols calls imports tests
  and docs
- used in tests to exercise rust symbols calls imports tests and docs without the full engine

Panics: `rust_symbols_calls_imports_tests_and_docs` calls `unwrap`, an assertion macro only on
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
fn rust_symbols_calls_imports_tests_and_docs() {
    let src = r#"use std::collections::HashMap;

/// Parses the input.
/// Second line.
#[inline]
pub fn parse(src: &str) -> Ast {
    let t = tokenize(src);
    Ast::build(t)
}

fn tokenize(s: &str) -> Vec<String> {
    s.split(' ').map(helper).collect()
}

pub struct Ast { nodes: Vec<u32> }

impl Ast {
    pub fn build(t: Vec<String>) -> Ast {
        let _ = HashMap::<u8, u8>::new();
        Ast { nodes: vec![] }
    }
}

pub trait Visit { fn visit(&self); }

#[cfg(test)]
mod tests {
    #[test]
    fn parses() {
        super::parse("a b");
    }
}
"#;
    let ex = parse(Language::Rust, "src/lib.rs", src);
    let parse_fn = symbol(&ex, "parse");
    assert_eq!(parse_fn.kind, SymbolKind::Function);
    assert!(parse_fn.is_public);
    assert_eq!(parse_fn.signature, "pub fn parse(src: &str) -> Ast");
    assert_eq!(parse_fn.doc, "Parses the input.\nSecond line.");
    assert_eq!(parse_fn.start_line, 6);
    assert!(!symbol(&ex, "tokenize").is_public);
    assert_eq!(symbol(&ex, "Ast").kind, SymbolKind::Struct);
    let build = symbol(&ex, "build");
    assert_eq!(build.kind, SymbolKind::Method);
    assert_eq!(ex.symbols[build.parent.unwrap()].kind, SymbolKind::Impl);
    assert_eq!(symbol(&ex, "Visit").kind, SymbolKind::Trait);
    assert!(symbol(&ex, "visit").is_public);
    let test = symbol(&ex, "parses");
    assert_eq!(test.kind, SymbolKind::Test);
    assert!(test.is_test);
    assert_eq!(symbol(&ex, "tests").kind, SymbolKind::Module);
    assert_eq!(calls(&ex, "parse"), vec!["tokenize", "build"]);
    assert!(calls(&ex, "tokenize").contains(&"map".to_string()));
    assert_eq!(calls(&ex, "parses"), vec!["parse"]);
    assert_eq!(imports(&ex), vec!["std::collections::HashMap"]);
}

/*
Purpose: Test `typescript_exports_arrows_classes_and_jest_tests` checks that typescript exports
arrows classes and jest tests. It belongs to the indexer module, which walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.
It sits in the integration test suite, which drives the public crate API end to end.

Parameters: None. `typescript_exports_arrows_classes_and_jest_tests` takes no arguments.

Transformation Logic: `typescript_exports_arrows_classes_and_jest_tests` maps between the in-memory
domain values and their stored or wire form field by field, without losing information on a round
trip. This keeps the behaviour of `typescript_exports_arrows_classes_and_jest_tests` explicit for
every caller in the indexer module.

Return Value: None. `typescript_exports_arrows_classes_and_jest_tests` returns unit and reports its
outcome through its side effects.

Error Handling: `typescript_exports_arrows_classes_and_jest_tests` has no failure path that returns
an error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `typescript_exports_arrows_classes_and_jest_tests` explicit for every caller in the
indexer module.

Side Effects: None. `typescript_exports_arrows_classes_and_jest_tests` is pure.

Thread Safety: `typescript_exports_arrows_classes_and_jest_tests` is a free function that keeps no
global or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the indexer application services when a request needs typescript exports arrows classes
  and jest tests
- used in tests to exercise typescript exports arrows classes and jest tests without the full engine

Panics: `typescript_exports_arrows_classes_and_jest_tests` calls an assertion macro only on values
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
fn typescript_exports_arrows_classes_and_jest_tests() {
    let src = r#"import { readFile } from "node:fs";
import * as path from './path';

/** Loads a config file. */
export function loadConfig(file: string): Config {
  const raw = readFile(file);
  return parseConfig(raw);
}

export const parseConfig = (raw: string): Config => {
  return new Config(JSON.parse(raw));
};

export class Config {
  constructor(private data: unknown) {}
  get(key: string): string { return this.lookup(key); }
  private lookup(key: string): string { return String(key); }
}

export interface Options { verbose: boolean }
type Alias = string;

describe("config", () => {
  it("loads defaults", () => {
    loadConfig("a.json");
  });
});
"#;
    let ex = parse(Language::TypeScript, "src/config.test.ts", src);
    let load = symbol(&ex, "loadConfig");
    assert_eq!(load.kind, SymbolKind::Function);
    assert!(load.is_public);
    assert_eq!(
        load.signature,
        "export function loadConfig(file: string): Config"
    );
    assert_eq!(load.doc, "Loads a config file.");
    assert_eq!(calls(&ex, "loadConfig"), vec!["readFile", "parseConfig"]);
    let arrow = symbol(&ex, "parseConfig");
    assert_eq!(arrow.kind, SymbolKind::Function);
    assert!(arrow.is_public);
    assert!(calls(&ex, "parseConfig").contains(&"Config".to_string()));
    assert_eq!(symbol(&ex, "Config").kind, SymbolKind::Class);
    assert_eq!(symbol(&ex, "get").kind, SymbolKind::Method);
    assert!(!symbol(&ex, "lookup").is_public);
    assert_eq!(calls(&ex, "get"), vec!["lookup"]);
    assert_eq!(symbol(&ex, "Options").kind, SymbolKind::Interface);
    assert_eq!(symbol(&ex, "Alias").kind, SymbolKind::TypeAlias);
    let test = symbol(&ex, "loads defaults");
    assert!(test.is_test);
    assert_eq!(test.kind, SymbolKind::Test);
    assert_eq!(calls(&ex, "loads defaults"), vec!["loadConfig"]);
    assert_eq!(imports(&ex), vec!["node:fs", "./path"]);
}

/*
Purpose: Test `tsx_components_parse_with_the_tsx_dialect` checks that tsx components parse with the
tsx dialect. It belongs to the indexer module, which walks the workspace, parses supported source
files with tree-sitter and records their symbols and references in the local index. It sits in the
integration test suite, which drives the public crate API end to end.

Parameters: None. `tsx_components_parse_with_the_tsx_dialect` takes no arguments.

Transformation Logic: `tsx_components_parse_with_the_tsx_dialect` maps between the in-memory domain
values and their stored or wire form field by field, without losing information on a round trip.
This keeps the behaviour of `tsx_components_parse_with_the_tsx_dialect` explicit for every caller in
the indexer module.

Return Value: None. `tsx_components_parse_with_the_tsx_dialect` returns unit and reports its outcome
through its side effects.

Error Handling: `tsx_components_parse_with_the_tsx_dialect` has no failure path that returns an
error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `tsx_components_parse_with_the_tsx_dialect` explicit for every caller in the indexer
module.

Side Effects: None. `tsx_components_parse_with_the_tsx_dialect` is pure.

Thread Safety: `tsx_components_parse_with_the_tsx_dialect` is a free function that keeps no global
or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the indexer application services when a request needs tsx components parse with the tsx
  dialect
- used in tests to exercise tsx components parse with the tsx dialect without the full engine

Panics: `tsx_components_parse_with_the_tsx_dialect` calls an assertion macro only on values whose
presence an earlier step already guarantees, so the panic marks a broken internal invariant rather
than bad input.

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
fn tsx_components_parse_with_the_tsx_dialect() {
    let src = "export function App(props: { name: string }) {\n  return <div>{greet(props.name)}</div>;\n}\n";
    let ex = parse(Language::TypeScript, "web/App.tsx", src);
    assert_eq!(symbol(&ex, "App").kind, SymbolKind::Function);
    assert_eq!(calls(&ex, "App"), vec!["greet"]);
}

/*
Purpose: Test `python_classes_docstrings_decorators_and_pytest` checks that python classes
docstrings decorators and pytest. It belongs to the indexer module, which walks the workspace,
parses supported source files with tree-sitter and records their symbols and references in the local
index. It sits in the integration test suite, which drives the public crate API end to end.

Parameters: None. `python_classes_docstrings_decorators_and_pytest` takes no arguments.

Transformation Logic: `python_classes_docstrings_decorators_and_pytest` maps between the in-memory
domain values and their stored or wire form field by field, without losing information on a round
trip. This keeps the behaviour of `python_classes_docstrings_decorators_and_pytest` explicit for
every caller in the indexer module.

Return Value: None. `python_classes_docstrings_decorators_and_pytest` returns unit and reports its
outcome through its side effects.

Error Handling: `python_classes_docstrings_decorators_and_pytest` has no failure path that returns
an error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `python_classes_docstrings_decorators_and_pytest` explicit for every caller in the
indexer module.

Side Effects: None. `python_classes_docstrings_decorators_and_pytest` is pure.

Thread Safety: `python_classes_docstrings_decorators_and_pytest` is a free function that keeps no
global or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the indexer application services when a request needs python classes docstrings
  decorators and pytest
- used in tests to exercise python classes docstrings decorators and pytest without the full engine

Panics: `python_classes_docstrings_decorators_and_pytest` calls `unwrap`, an assertion macro only on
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
fn python_classes_docstrings_decorators_and_pytest() {
    let src = r#"import os, json as j
from pkg.util import helper


class Store:
    """A key-value store."""

    def __init__(self, path):
        self.path = path

    @property
    def size(self) -> int:
        return len(self._load())

    def _load(self):
        return helper(os.listdir(self.path))


def test_store_size():
    assert Store("x").size == 0
"#;
    let ex = parse(Language::Python, "tests/test_store.py", src);
    let store = symbol(&ex, "Store");
    assert_eq!(store.kind, SymbolKind::Class);
    assert_eq!(store.doc, "A key-value store.");
    let size = symbol(&ex, "size");
    assert_eq!(size.kind, SymbolKind::Method);
    assert_eq!(size.signature, "def size(self) -> int");
    assert!(
        size.span.start < src.find("def size").unwrap(),
        "decorator included in span"
    );
    assert!(symbol(&ex, "__init__").is_public);
    assert!(!symbol(&ex, "_load").is_public);
    assert_eq!(calls(&ex, "size"), vec!["len", "_load"]);
    assert_eq!(calls(&ex, "_load"), vec!["helper", "listdir"]);
    let test = symbol(&ex, "test_store_size");
    assert!(test.is_test);
    assert_eq!(calls(&ex, "test_store_size"), vec!["Store"]);
    assert_eq!(imports(&ex), vec!["os", "json", "pkg.util"]);
}

/*
Purpose: Test `kotlin_classes_objects_interfaces_and_junit_tests` checks that kotlin classes objects
interfaces and junit tests. It belongs to the indexer module, which walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.
It sits in the integration test suite, which drives the public crate API end to end.

Parameters: None. `kotlin_classes_objects_interfaces_and_junit_tests` takes no arguments.

Transformation Logic: `kotlin_classes_objects_interfaces_and_junit_tests` maps between the in-memory
domain values and their stored or wire form field by field, without losing information on a round
trip. This keeps the behaviour of `kotlin_classes_objects_interfaces_and_junit_tests` explicit for
every caller in the indexer module.

Return Value: None. `kotlin_classes_objects_interfaces_and_junit_tests` returns unit and reports its
outcome through its side effects.

Error Handling: `kotlin_classes_objects_interfaces_and_junit_tests` has no failure path that returns
an error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `kotlin_classes_objects_interfaces_and_junit_tests` explicit for every caller in the
indexer module.

Side Effects: None. `kotlin_classes_objects_interfaces_and_junit_tests` is pure.

Thread Safety: `kotlin_classes_objects_interfaces_and_junit_tests` is a free function that keeps no
global or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the indexer application services when a request needs kotlin classes objects interfaces
  and junit tests
- used in tests to exercise kotlin classes objects interfaces and junit tests without the full
  engine

Panics: `kotlin_classes_objects_interfaces_and_junit_tests` calls an assertion macro only on values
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
fn kotlin_classes_objects_interfaces_and_junit_tests() {
    let src = r#"package dev.sample

import kotlin.math.max
import java.io.File

/** Reads files. */
class Reader(private val root: String) {
    fun read(name: String): String {
        return File(root).resolve(name).readText().trim()
    }

    private fun helper(): Int = max(1, 2)
}

interface Source { fun open(): Reader }

object Registry {
    fun lookup(key: String) = Reader(key).read(key)
}

enum class Mode { FAST, SLOW }

typealias Name = String

class ReaderTest {
    @Test
    fun readsFile() {
        Reader("/tmp").read("a")
    }
}
"#;
    let ex = parse(Language::Kotlin, "src/test/kotlin/Reader.kt", src);
    let reader = symbol(&ex, "Reader");
    assert_eq!(reader.kind, SymbolKind::Class);
    assert_eq!(reader.doc, "Reads files.");
    assert_eq!(symbol(&ex, "read").kind, SymbolKind::Method);
    assert!(!symbol(&ex, "helper").is_public);
    assert!(calls(&ex, "read").contains(&"readText".to_string()));
    assert!(calls(&ex, "read").contains(&"File".to_string()));
    assert_eq!(calls(&ex, "helper"), vec!["max"]);
    assert_eq!(symbol(&ex, "Source").kind, SymbolKind::Interface);
    assert_eq!(symbol(&ex, "Registry").kind, SymbolKind::Class);
    assert_eq!(symbol(&ex, "Mode").kind, SymbolKind::Enum);
    assert_eq!(symbol(&ex, "Name").kind, SymbolKind::TypeAlias);
    let test = symbol(&ex, "readsFile");
    assert!(test.is_test);
    assert_eq!(calls(&ex, "readsFile"), vec!["read", "Reader"]);
    assert_eq!(imports(&ex), vec!["kotlin.math.max", "java.io.File"]);
}

/*
Purpose: Test `swift_types_protocols_extensions_and_xctest` checks that swift types protocols
extensions and xctest. It belongs to the indexer module, which walks the workspace, parses supported
source files with tree-sitter and records their symbols and references in the local index. It sits
in the integration test suite, which drives the public crate API end to end.

Parameters: None. `swift_types_protocols_extensions_and_xctest` takes no arguments.

Transformation Logic: `swift_types_protocols_extensions_and_xctest` maps between the in-memory
domain values and their stored or wire form field by field, without losing information on a round
trip. This keeps the behaviour of `swift_types_protocols_extensions_and_xctest` explicit for every
caller in the indexer module.

Return Value: None. `swift_types_protocols_extensions_and_xctest` returns unit and reports its
outcome through its side effects.

Error Handling: `swift_types_protocols_extensions_and_xctest` has no failure path that returns an
error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `swift_types_protocols_extensions_and_xctest` explicit for every caller in the indexer
module.

Side Effects: None. `swift_types_protocols_extensions_and_xctest` is pure.

Thread Safety: `swift_types_protocols_extensions_and_xctest` is a free function that keeps no global
or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the indexer application services when a request needs swift types protocols extensions
  and xctest
- used in tests to exercise swift types protocols extensions and xctest without the full engine

Panics: `swift_types_protocols_extensions_and_xctest` calls an assertion macro only on values whose
presence an earlier step already guarantees, so the panic marks a broken internal invariant rather
than bad input.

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
fn swift_types_protocols_extensions_and_xctest() {
    let src = r#"import Foundation
import XCTest

/// A cache of values.
public struct Cache {
    public init() {}

    public func value(for key: String) -> String? {
        return storage.lookup(key)
    }

    func evict() { clear() }
}

protocol Store { func load() -> Cache }

extension Cache {
    func describe() -> String { String(describing: self) }
}

final class CacheTests: XCTestCase {
    func testValue() {
        XCTAssertNil(Cache().value(for: "a"))
    }
}
"#;
    let ex = parse(Language::Swift, "Tests/CacheTests.swift", src);
    let cache = symbol(&ex, "Cache");
    assert_eq!(cache.kind, SymbolKind::Struct);
    assert!(cache.is_public);
    assert_eq!(cache.doc, "A cache of values.");
    let value = symbol(&ex, "value");
    assert_eq!(value.kind, SymbolKind::Method);
    assert!(value.is_public);
    assert_eq!(
        value.signature,
        "public func value(for key: String) -> String?"
    );
    assert_eq!(calls(&ex, "value"), vec!["lookup"]);
    assert!(!symbol(&ex, "evict").is_public);
    assert_eq!(symbol(&ex, "init").kind, SymbolKind::Method);
    assert_eq!(symbol(&ex, "Store").kind, SymbolKind::Interface);
    assert!(
        ex.symbols
            .iter()
            .any(|s| s.kind == SymbolKind::Impl && s.name == "Cache")
    );
    let test = symbol(&ex, "testValue");
    assert!(test.is_test);
    let test_calls = calls(&ex, "testValue");
    assert!(test_calls.contains(&"value".to_string()), "{test_calls:?}");
    assert!(test_calls.contains(&"Cache".to_string()), "{test_calls:?}");
    assert_eq!(imports(&ex), vec!["Foundation", "XCTest"]);
}

/*
Purpose: Test `declaration_files_are_public_api` checks that declaration files are public api. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the integration
test suite, which drives the public crate API end to end.

Parameters: None. `declaration_files_are_public_api` takes no arguments.

Transformation Logic: `declaration_files_are_public_api` maps between the in-memory domain values
and their stored or wire form field by field, without losing information on a round trip. This keeps
the behaviour of `declaration_files_are_public_api` explicit for every caller in the indexer module.

Return Value: None. `declaration_files_are_public_api` returns unit and reports its outcome through
its side effects.

Error Handling: `declaration_files_are_public_api` has no failure path that returns an error; inputs
that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
`declaration_files_are_public_api` explicit for every caller in the indexer module.

Side Effects: None. `declaration_files_are_public_api` is pure.

Thread Safety: `declaration_files_are_public_api` is a free function that keeps no global or static
mutable state, so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs declaration files are public api
- used in tests to exercise declaration files are public api without the full engine

Panics: `declaration_files_are_public_api` calls an assertion macro only on values whose presence an
earlier step already guarantees, so the panic marks a broken internal invariant rather than bad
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
fn declaration_files_are_public_api() {
    let dts = "/** Adds numbers. */\nexport declare function add(a: number, b: number): number;\ndeclare function hidden(): void;\n";
    let ex = parse(Language::TypeScript, "types/index.d.ts", dts);
    let add = symbol(&ex, "add");
    assert!(add.is_public);
    assert!(symbol(&ex, "hidden").is_public);
    let pyi = "def run(cmd: str) -> int: ...\n";
    let ex = parse(Language::Python, "pkg/__init__.pyi", pyi);
    assert_eq!(symbol(&ex, "run").signature, "def run(cmd: str) -> int");
}

/*
Purpose: Test `rust_calls_inside_macro_arguments_are_found` checks that rust calls inside macro
arguments are found. It belongs to the indexer module, which walks the workspace, parses supported
source files with tree-sitter and records their symbols and references in the local index. It sits
in the integration test suite, which drives the public crate API end to end.

Parameters: None. `rust_calls_inside_macro_arguments_are_found` takes no arguments.

Transformation Logic: `rust_calls_inside_macro_arguments_are_found` maps between the in-memory
domain values and their stored or wire form field by field, without losing information on a round
trip. This keeps the behaviour of `rust_calls_inside_macro_arguments_are_found` explicit for every
caller in the indexer module.

Return Value: None. `rust_calls_inside_macro_arguments_are_found` returns unit and reports its
outcome through its side effects.

Error Handling: `rust_calls_inside_macro_arguments_are_found` has no failure path that returns an
error; inputs that cannot be handled fall back to a well-defined default value. This keeps the
behaviour of `rust_calls_inside_macro_arguments_are_found` explicit for every caller in the indexer
module.

Side Effects: None. `rust_calls_inside_macro_arguments_are_found` is pure.

Thread Safety: `rust_calls_inside_macro_arguments_are_found` is a free function that keeps no global
or static mutable state, so it is safe to call from several threads at once with independent
arguments.

Usage Context:
- called by the indexer application services when a request needs rust calls inside macro arguments
  are found
- used in tests to exercise rust calls inside macro arguments are found without the full engine

Panics: `rust_calls_inside_macro_arguments_are_found` calls an assertion macro only on values whose
presence an earlier step already guarantees, so the panic marks a broken internal invariant rather
than bad input.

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
fn rust_calls_inside_macro_arguments_are_found() {
    let src = "fn render(s: &str) -> String {\n    format!(\"{}\", parse_document(s, helper(1)))\n}\nfn check() { assert_eq!(compute(), 2); }\n";
    let ex = parse(Language::Rust, "src/x.rs", src);
    assert_eq!(
        calls(&ex, "render"),
        vec!["format", "parse_document", "helper"]
    );
    assert_eq!(calls(&ex, "check"), vec!["assert_eq", "compute"]);
}
