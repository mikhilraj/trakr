//! Real Tree-sitter extraction across the five languages.

use indexer_domain::{FileExtract, SourceParser};
use indexer_infrastructure::TreeSitterParserAdapter;
use shared_api_domain::{EdgeKind, Language, SymbolKind};

fn parse(language: Language, path: &str, source: &str) -> FileExtract {
    TreeSitterParserAdapter::new()
        .parse(language, path, source.as_bytes())
        .expect("parse")
}

fn symbol<'a>(extract: &'a FileExtract, name: &str) -> &'a indexer_domain::Symbol {
    extract
        .symbols
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no symbol {name}: {:#?}", extract.symbols))
}

fn calls(extract: &FileExtract, from: &str) -> Vec<String> {
    let index = extract.symbols.iter().position(|s| s.name == from).unwrap();
    extract
        .calls_from(index)
        .into_iter()
        .map(str::to_string)
        .collect()
}

fn imports(extract: &FileExtract) -> Vec<String> {
    extract
        .references
        .iter()
        .filter(|r| r.kind == EdgeKind::Imports)
        .map(|r| r.name.clone())
        .collect()
}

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

#[test]
fn tsx_components_parse_with_the_tsx_dialect() {
    let src = "export function App(props: { name: string }) {\n  return <div>{greet(props.name)}</div>;\n}\n";
    let ex = parse(Language::TypeScript, "web/App.tsx", src);
    assert_eq!(symbol(&ex, "App").kind, SymbolKind::Function);
    assert_eq!(calls(&ex, "App"), vec!["greet"]);
}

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
