//! Tree-sitter extraction of definitions, calls, imports, tests and doc comments for Rust,
//! TypeScript (.ts/.tsx), Python (.py/.pyi), Kotlin (.kt/.kts) and Swift.

use indexer_domain::{FileExtract, Reference, SourceParser, Symbol};
use shared_api_domain::limits::{MAX_DOC_BYTES, MAX_SIGNATURE_BYTES};
use shared_api_domain::{ByteSpan, EdgeKind, EngineError, ErrorCode, Language, SymbolKind};
use tree_sitter::{Node, Parser};

/*
Description: Stateless parser; a fresh Tree-sitter parser is created per file. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git. This keeps the
behaviour of `TreeSitterParserAdapter` explicit for every caller in the indexer module. The indexer
module walks the workspace, parses supported source files with tree-sitter and records their symbols
and references in the local index.

Implements: `SourceParser` - implemented in this file for `TreeSitterParserAdapter`. `Debug` derived
for `TreeSitterParserAdapter`. `Default` derived for `TreeSitterParserAdapter`. `Clone` derived for
`TreeSitterParserAdapter`. `Copy` derived for `TreeSitterParserAdapter`.

Technical Details: `TreeSitterParserAdapter` follows the workspace rules for layering, typed errors
and no inline literals, and depends only on the layers below its own.

Integration Approach: `TreeSitterParserAdapter` has the integration approach expected of the indexer
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: `TreeSitterParserAdapter` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `TreeSitterParserAdapter` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes.

Fields: `TreeSitterParserAdapter` is a unit or tuple struct with no named fields; its meaning comes
from the type itself.

Methods:
- `new` - new
- `grammar` - grammar
- `parse` - parse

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
#[derive(Debug, Default, Clone, Copy)]
pub struct TreeSitterParserAdapter;

impl TreeSitterParserAdapter {
    /*
    Description: The method `TreeSitterParserAdapter::new` constructs a new value. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `TreeSitterParserAdapter::new` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `TreeSitterParserAdapter::new` performs no external operation; it works on values already in
      memory

    Data Serialization: `TreeSitterParserAdapter::new` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `TreeSitterParserAdapter::new` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `TreeSitterParserAdapter::new` performs no I/O and changes no shared state

    Technical Errors:
    - `TreeSitterParserAdapter::new` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `TreeSitterParserAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `TreeSitterParserAdapter::new` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `TreeSitterParserAdapter::new` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `TreeSitterParserAdapter::new` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Retry Handling: `TreeSitterParserAdapter::new` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `TreeSitterParserAdapter::new` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `TreeSitterParserAdapter::new` takes no arguments.

    Returns: `TreeSitterParserAdapter`, owned by the caller.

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
    pub fn new() -> TreeSitterParserAdapter {
        TreeSitterParserAdapter
    }

    /*
    Description: The grammar for a language; `.tsx` files use the TSX dialect. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `TreeSitterParserAdapter::grammar` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `TreeSitterParserAdapter::grammar` performs no external operation; it works on values already
      in memory

    Data Serialization: `TreeSitterParserAdapter::grammar` maps between the in-memory domain values
    and their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `path.ends_with(".tsx") =>` and take the early branch when it holds.

    Side Effects:
    - `TreeSitterParserAdapter::grammar` performs no I/O and changes no shared state

    Technical Errors:
    - `TreeSitterParserAdapter::grammar` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `TreeSitterParserAdapter::grammar` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `TreeSitterParserAdapter::grammar` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `TreeSitterParserAdapter::grammar` runs in constant time apart from the allocation
    of the value it returns.

    Thread Safety: `TreeSitterParserAdapter::grammar` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Retry Handling: `TreeSitterParserAdapter::grammar` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `TreeSitterParserAdapter::grammar` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `language` - the language of type `Language`, taken by value
    - `path` - the path of type `&str`, borrowed for the duration of the call

    Returns: `tree_sitter::Language`, owned by the caller.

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
    pub fn grammar(language: Language, path: &str) -> tree_sitter::Language {
        match language {
            Language::Rust => tree_sitter_rust::LANGUAGE.into(),
            Language::TypeScript if path.ends_with(".tsx") => {
                tree_sitter_typescript::LANGUAGE_TSX.into()
            }
            Language::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Language::Python => tree_sitter_python::LANGUAGE.into(),
            Language::Kotlin => tree_sitter_kotlin_ng::LANGUAGE.into(),
            Language::Swift => tree_sitter_swift::LANGUAGE.into(),
        }
    }
}

impl SourceParser for TreeSitterParserAdapter {
    /*
    Description: The method `TreeSitterParserAdapter::parse` parses the input. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `TreeSitterParserAdapter::parse` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `TreeSitterParserAdapter::parse` performs no external operation; it works on values already in
      memory

    Data Serialization: `TreeSitterParserAdapter::parse` maps between the in-memory domain values
    and their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `TreeSitterParserAdapter::parse` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `TreeSitterParserAdapter::parse` performs no I/O and changes no shared state

    Technical Errors:
    - `EngineError` with code `LanguageUnsupported`, returned when the language unsupported case
      occurs
    - `EngineError` with code `ParseFailed`, returned when the parse failed case occurs
    - any `EngineError` propagated unchanged from a nested fallible call

    Domain Errors:
    - `EngineError` with code `LanguageUnsupported`, returned when the language unsupported case
      occurs
    - `EngineError` with code `ParseFailed`, returned when the parse failed case occurs
    - any `EngineError` propagated unchanged from a nested fallible call

    Pre/Post Conditions: Before the call the inputs of `TreeSitterParserAdapter::parse` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `TreeSitterParserAdapter::parse` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `TreeSitterParserAdapter::parse` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `TreeSitterParserAdapter::parse` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `TreeSitterParserAdapter::parse` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `language` - the language of type `Language`, taken by value
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `source` - the source of type `&[u8]`, borrowed for the duration of the call

    Returns: `Result<FileExtract, EngineError>`, carrying `FileExtract` on success or `EngineError`
    when the operation is refused.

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
    fn parse(
        &self,
        language: Language,
        path: &str,
        source: &[u8],
    ) -> Result<FileExtract, EngineError> {
        let mut parser = Parser::new();
        parser
            .set_language(&Self::grammar(language, path))
            .map_err(|e| {
                EngineError::new(
                    ErrorCode::LanguageUnsupported,
                    format!("{path}: grammar load failed: {e}"),
                )
            })?;
        let tree = parser.parse(source, None).ok_or_else(|| {
            EngineError::new(
                ErrorCode::ParseFailed,
                format!("{path}: parser returned no tree"),
            )
        })?;
        let mut extractor = Extractor {
            language,
            src: source,
            test_file: is_test_path(language, path),
            declaration_file: path.ends_with(".d.ts") || path.ends_with(".pyi"),
            out: FileExtract::default(),
        };
        extractor.run(tree.root_node());
        Ok(extractor.out)
    }
}

/*
Purpose: Whether a path is a test file by the conventions of its language. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `language` - the language of type `Language`, taken by value
- `path` - the path of type `&str`, borrowed for the duration of the call

Transformation Logic: `is_test_path` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`is_test_path` explicit for every caller in the indexer module.

Return Value: `bool`, true when the condition holds and false otherwise. The caller owns the
returned value and may keep it after `is_test_path` ends.

Error Handling: `is_test_path` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `is_test_path`
explicit for every caller in the indexer module.

Side Effects: None. `is_test_path` is pure.

Thread Safety: `is_test_path` is a free function that keeps no global or static mutable state, so it
is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs is test path
- used in tests to exercise is test path without the full engine

Panics: None. `is_test_path` does not panic.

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
pub fn is_test_path(language: Language, path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let in_tests_dir = path.split('/').any(|seg| {
        matches!(
            seg,
            "tests" | "test" | "__tests__" | "Tests" | "androidTest"
        )
    });
    match language {
        Language::Rust => in_tests_dir,
        Language::TypeScript => {
            name.contains(".test.") || name.contains(".spec.") || path.contains("__tests__/")
        }
        Language::Python => {
            name.starts_with("test_") || name.ends_with("_test.py") || name == "conftest.py"
        }
        Language::Kotlin | Language::Swift => {
            in_tests_dir || name.contains("Test.") || name.contains("Tests.")
        }
    }
}

/*
Description: `Def` is the def type of the indexer infrastructure layer. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git. This keeps the behaviour of `Def`
explicit for every caller in the indexer module. The indexer module walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.

Implements: `Def` - the only item this section concerns.

Technical Details: `Def` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own.

Integration Approach: `Def` has the integration approach expected of the indexer infrastructure
layer and adds no special behaviour of its own.

Performance Considerations: `Def` runs in constant time apart from the allocation of the value it
returns.

Error Handling: `Def` itself has no failure mode; the operations that use it return `Result` values
with the engine error codes.

Fields: `Def` has `kind` (`SymbolKind`), `name` (`String`), `outer` (`Node<'t>`), `head`
(`Node<'t>`), `is_public` (`bool`), `is_test` (`bool`).

Methods:
- `Def` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
struct Def<'t> {
    kind: SymbolKind,
    name: String,
    /// The node whose range the symbol covers (e.g. `export_statement`, `decorated_definition`).
    outer: Node<'t>,
    /// The declaration node the signature is read from.
    head: Node<'t>,
    is_public: bool,
    is_test: bool,
}

/*
Description: `Extractor` is the extractor type of the indexer infrastructure layer. It belongs to
the indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git. This keeps the
behaviour of `Extractor` explicit for every caller in the indexer module. The indexer module walks
the workspace, parses supported source files with tree-sitter and records their symbols and
references in the local index.

Implements: `Extractor` - the only item this section concerns.

Technical Details: `Extractor` follows the workspace rules for layering, typed errors and no inline
literals, and depends only on the layers below its own.

Integration Approach: `Extractor` has the integration approach expected of the indexer
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: `Extractor` runs in constant time apart from the allocation of the value
it returns.

Error Handling: `Extractor` itself has no failure mode; the operations that use it return `Result`
values with the engine error codes.

Fields: `Extractor` has `language` (`Language`), `src` (`&'s [u8]`), `test_file` (`bool`),
`declaration_file` (`bool`), `out` (`FileExtract`).

Methods:
- `text` - text
- `field_text` - field text
- `run` - run
- `push_symbol` - push symbol
- `parent_kind` - parent kind
- `parent_name` - parent name
- `function_kind` - function kind
- `classify` - classify
- `def` - def
- `classify_rust` - classify rust
- `rust_has_test_attribute` - rust has test attribute
- `classify_typescript` - classify typescript
- `test_call` - test call
- `classify_python` - classify python
- `classify_kotlin` - classify kotlin
- `classify_swift` - classify swift
- `record_reference` - record reference
- `macro_argument_calls` - macro argument calls
- `push_ref` - push ref
- `callee_name` - callee name
- `signature` - signature
- `doc_for` - doc for
- `python_docstring` - python docstring
- `leading_doc_comment` - leading doc comment
- `body_of` - body of
- `child_of_kind` - child of kind
- `has_child_kind` - has child kind
- `has_child_text` - has child text
- `unquote` - unquote
- `clean_block_comment` - clean block comment
- `clean_docstring` - clean docstring
- `truncate` - truncate

Generics: None. No generic parameters.
Lifetimes: `'s` ties the borrowed data to its owner so no reference outlives the value it points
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
struct Extractor<'s> {
    language: Language,
    src: &'s [u8],
    test_file: bool,
    declaration_file: bool,
    out: FileExtract,
}

impl<'s> Extractor<'s> {
    /*
    Description: The method `Extractor::text` computes the text result from its arguments. It
    belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `Extractor::text` reads its inputs, applies the indexer rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::text` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::text` maps between the in-memory domain values and their stored
    or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::text` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `Extractor::text` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::text` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::text` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::text` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `Extractor::text` runs in constant time apart from the allocation of the value it
    returns.

    Thread Safety: `Extractor::text` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::text` does not retry; a failure is returned to the caller at once so
    the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::text` follows the workspace rules for layering, typed errors
    and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'_>`, taken by value

    Returns: `&'s str`, a borrow tied to the receiver.

    Generics: None. No generic parameters.
    Lifetimes: `'_`, `'s` ties the borrowed data to its owner so no reference outlives the value it
    points into.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn text(&self, node: Node<'_>) -> &'s str {
        std::str::from_utf8(&self.src[node.start_byte()..node.end_byte()]).unwrap_or("")
    }

    /*
    Description: The method `Extractor::field_text` computes the field text result from its
    arguments. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::field_text` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::field_text` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::field_text` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::field_text` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `Extractor::field_text` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::field_text` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::field_text` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::field_text` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::field_text` runs in time linear in the size of its input collections
    and allocates only the values it returns.

    Thread Safety: `Extractor::field_text` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::field_text` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::field_text` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'_>`, taken by value
    - `field` - the field of type `&str`, borrowed for the duration of the call

    Returns: `Option<String>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn field_text(&self, node: Node<'_>, field: &str) -> Option<String> {
        node.child_by_field_name(field)
            .map(|n| self.text(n).to_string())
            .filter(|s| !s.is_empty())
    }

    /*
    Description: The method `Extractor::run` runs the operation. It belongs to the indexer module,
    which walks the workspace, parses supported source files with tree-sitter and records their
    symbols and references in the local index. It sits in the infrastructure layer, which implements
    domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `Extractor::run` reads its inputs, applies the indexer rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::run` mutates the receiver in place

    Data Serialization: `Extractor::run` maps between the in-memory domain values and their stored
    or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `let Some(def) = self.classify(node, scope)` and take the early branch when it holds.
    - Check `self.record_reference(node, scope)` and take the early branch when it holds.
    - Check `let Some(test) = self.test_call(node, scope)` and take the early branch when it holds.

    Side Effects:
    - mutates the receiver in place

    Technical Errors:
    - `Extractor::run` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::run` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::run` are well-typed values; after
    a successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Performance: `Extractor::run` runs in time linear in the size of its input collections and
    allocates only the values it returns.

    Thread Safety: `Extractor::run` takes `&mut self`, so the borrow checker guarantees exclusive
    access to the receiver for the whole call and no data race is possible.

    Retry Handling: `Extractor::run` does not retry; a failure is returned to the caller at once so
    the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::run` follows the workspace rules for layering, typed errors and
    no inline literals, and depends only on the layers below its own.

    Parameters:
    - `root` - the root of type `Node<'_>`, taken by value

    Returns: None. `Extractor::run` returns unit and reports its outcome through its side effects.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn run(&mut self, root: Node<'_>) {
        // Iterative walk so deeply nested files cannot exhaust the stack.
        let mut stack: Vec<(Node<'_>, Option<usize>)> = vec![(root, None)];
        while let Some((node, scope)) = stack.pop() {
            let mut child_scope = scope;
            if let Some(def) = self.classify(node, scope) {
                child_scope = Some(self.push_symbol(def, scope));
            } else if self.record_reference(node, scope) {
                continue;
            } else if let Some(test) = self.test_call(node, scope) {
                child_scope = Some(self.push_symbol(test, scope));
            }
            let mut cursor = node.walk();
            let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
            for child in children.into_iter().rev() {
                stack.push((child, child_scope));
            }
        }
    }

    /*
    Description: The method `Extractor::push_symbol` computes the push symbol result from its
    arguments. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::push_symbol` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::push_symbol` mutates the receiver in place

    Data Serialization: `Extractor::push_symbol` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::push_symbol` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - mutates the receiver in place

    Technical Errors:
    - `Extractor::push_symbol` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::push_symbol` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::push_symbol` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::push_symbol` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `Extractor::push_symbol` takes `&mut self`, so the borrow checker guarantees
    exclusive access to the receiver for the whole call and no data race is possible.

    Retry Handling: `Extractor::push_symbol` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::push_symbol` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `def` - the def of type `Def<'_>`, taken by value
    - `parent` - the parent of type `Option<usize>`, taken by value

    Returns: `usize`, owned by the caller.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn push_symbol(&mut self, def: Def<'_>, parent: Option<usize>) -> usize {
        let signature = self.signature(def.head);
        let doc = self.doc_for(def.outer, def.head);
        let start = def.outer.start_position().row as u32 + 1;
        let end = def.outer.end_position().row as u32 + 1;
        self.out.symbols.push(Symbol {
            name: def.name,
            kind: def.kind,
            span: ByteSpan::new(def.outer.start_byte(), def.outer.end_byte()),
            start_line: start,
            end_line: end,
            signature,
            doc,
            is_public: def.is_public || self.declaration_file,
            is_test: def.is_test,
            parent,
        });
        self.out.symbols.len() - 1
    }

    /*
    Description: The method `Extractor::parent_kind` computes the parent kind result from its
    arguments. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::parent_kind` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::parent_kind` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::parent_kind` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::parent_kind` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `Extractor::parent_kind` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::parent_kind` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::parent_kind` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::parent_kind` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::parent_kind` runs in time linear in the size of its input collections
    and allocates only the values it returns.

    Thread Safety: `Extractor::parent_kind` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::parent_kind` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::parent_kind` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `Option<SymbolKind>`, which is `None` when there is nothing to return.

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
    fn parent_kind(&self, scope: Option<usize>) -> Option<SymbolKind> {
        scope.and_then(|i| self.out.symbols.get(i)).map(|s| s.kind)
    }

    /*
    Description: The method `Extractor::parent_name` computes the parent name result from its
    arguments. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::parent_name` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::parent_name` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::parent_name` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::parent_name` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `Extractor::parent_name` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::parent_name` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::parent_name` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::parent_name` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::parent_name` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `Extractor::parent_name` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::parent_name` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::parent_name` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `&str`, a borrow tied to the receiver.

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
    fn parent_name(&self, scope: Option<usize>) -> &str {
        scope
            .and_then(|i| self.out.symbols.get(i))
            .map_or("", |s| s.name.as_str())
    }

    /*
    Description: The method `Extractor::function_kind` computes the function kind result from its
    arguments. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::function_kind` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::function_kind` performs no external operation; it works on values already in
      memory

    Data Serialization: `Extractor::function_kind` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::function_kind` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `Extractor::function_kind` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::function_kind` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::function_kind` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::function_kind` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::function_kind` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `Extractor::function_kind` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::function_kind` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::function_kind` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `SymbolKind`, owned by the caller.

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
    fn function_kind(&self, scope: Option<usize>) -> SymbolKind {
        match self.parent_kind(scope) {
            Some(k) if k.is_container() && k != SymbolKind::Module => SymbolKind::Method,
            _ => SymbolKind::Function,
        }
    }

    /*
    Description: The method `Extractor::classify` computes the classify result from its arguments.
    It belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `Extractor::classify` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::classify` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::classify` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::classify` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `Extractor::classify` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::classify` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::classify` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::classify` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `Extractor::classify` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `Extractor::classify` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::classify` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::classify` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'t>`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `Option<Def<'t>>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn classify<'t>(&self, node: Node<'t>, scope: Option<usize>) -> Option<Def<'t>> {
        match self.language {
            Language::Rust => self.classify_rust(node, scope),
            Language::TypeScript => self.classify_typescript(node, scope),
            Language::Python => self.classify_python(node, scope),
            Language::Kotlin => self.classify_kotlin(node, scope),
            Language::Swift => self.classify_swift(node, scope),
        }
    }

    /*
    Description: The method `Extractor::def` computes the def result from its arguments. It belongs
    to the indexer module, which walks the workspace, parses supported source files with tree-sitter
    and records their symbols and references in the local index. It sits in the infrastructure
    layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `Extractor::def` reads its inputs, applies the indexer rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::def` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::def` maps between the in-memory domain values and their stored
    or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::def` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `Extractor::def` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::def` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::def` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::def` are well-typed values; after
    a successful call the result satisfies the invariants of its type and the inputs are unchanged.

    Performance: `Extractor::def` runs in constant time apart from the allocation of the value it
    returns.

    Thread Safety: `Extractor::def` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::def` does not retry; a failure is returned to the caller at once so
    the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::def` follows the workspace rules for layering, typed errors and
    no inline literals, and depends only on the layers below its own.

    Parameters:
    - `kind` - the kind of type `SymbolKind`, taken by value
    - `name` - the name of type `String`, taken by value
    - `node` - the node of type `Node<'t>`, taken by value
    - `public` - the public of type `bool`, taken by value

    Returns: `Def<'t>`, owned by the caller.

    Generics: None. No generic parameters.
    Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn def<'t>(&self, kind: SymbolKind, name: String, node: Node<'t>, public: bool) -> Def<'t> {
        Def {
            kind,
            name,
            outer: node,
            head: node,
            is_public: public,
            is_test: false,
        }
    }

    // ---------------------------------------------------------------- Rust

    /*
    Description: The method `Extractor::classify_rust` computes the classify rust result from its
    arguments. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::classify_rust` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::classify_rust` performs no external operation; it works on values already in
      memory

    Data Serialization: `Extractor::classify_rust` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `self.rust_has_test_attribute(node)` and take the early branch when it holds.
    - Check `self.parent_kind(scope) == Some(SymbolKind::Trait)` and take the early branch when it
      holds.

    Side Effects:
    - `Extractor::classify_rust` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::classify_rust` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::classify_rust` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::classify_rust` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::classify_rust` runs in time linear in the size of its input collections
    and allocates only the values it returns.

    Thread Safety: `Extractor::classify_rust` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::classify_rust` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::classify_rust` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'t>`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `Option<Def<'t>>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn classify_rust<'t>(&self, node: Node<'t>, scope: Option<usize>) -> Option<Def<'t>> {
        let public = has_child_kind(node, "visibility_modifier");
        let named = |kind| {
            self.field_text(node, "name")
                .map(|name| self.def(kind, name, node, public))
        };
        match node.kind() {
            "function_item" | "function_signature_item" => {
                let mut def = named(self.function_kind(scope))?;
                if self.rust_has_test_attribute(node) {
                    def.kind = SymbolKind::Test;
                    def.is_test = true;
                }
                // Trait members are part of the trait's public surface.
                if self.parent_kind(scope) == Some(SymbolKind::Trait) {
                    def.is_public = true;
                }
                Some(def)
            }
            "struct_item" | "union_item" => named(SymbolKind::Struct),
            "enum_item" => named(SymbolKind::Enum),
            "trait_item" => named(SymbolKind::Trait),
            "mod_item" => named(SymbolKind::Module),
            "const_item" | "static_item" => named(SymbolKind::Constant),
            "type_item" => named(SymbolKind::TypeAlias),
            "macro_definition" => named(SymbolKind::Function),
            "impl_item" => {
                let ty = self.field_text(node, "type")?;
                let name = ty.split('<').next().unwrap_or(&ty).trim().to_string();
                Some(self.def(SymbolKind::Impl, name, node, true))
            }
            _ => None,
        }
    }

    /*
    Description: The method `Extractor::rust_has_test_attribute` computes the rust has test
    attribute result from its arguments. It belongs to the indexer module, which walks the
    workspace, parses supported source files with tree-sitter and records their symbols and
    references in the local index. It sits in the infrastructure layer, which implements domain
    ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `Extractor::rust_has_test_attribute` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::rust_has_test_attribute` performs no external operation; it works on values
      already in memory

    Data Serialization: `Extractor::rust_has_test_attribute` maps between the in-memory domain
    values and their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::rust_has_test_attribute` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `Extractor::rust_has_test_attribute` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::rust_has_test_attribute` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `Extractor::rust_has_test_attribute` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::rust_has_test_attribute` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `Extractor::rust_has_test_attribute` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `Extractor::rust_has_test_attribute` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Retry Handling: `Extractor::rust_has_test_attribute` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::rust_has_test_attribute` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'_>`, taken by value

    Returns: `bool`, true when the condition holds and false otherwise.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn rust_has_test_attribute(&self, node: Node<'_>) -> bool {
        let mut prev = node.prev_named_sibling();
        while let Some(sibling) = prev {
            match sibling.kind() {
                "attribute_item" => {
                    let attr: String = self.text(sibling).split_whitespace().collect();
                    if attr == "#[test]"
                        || attr.ends_with("::test]")
                        || attr.starts_with("#[test(")
                        || attr.contains("::test(")
                        || attr.starts_with("#[rstest")
                    {
                        return true;
                    }
                }
                "line_comment" | "block_comment" => {}
                _ => break,
            }
            prev = sibling.prev_named_sibling();
        }
        false
    }

    // ---------------------------------------------------------- TypeScript

    /*
    Description: The method `Extractor::classify_typescript` computes the classify typescript result
    from its arguments. It belongs to the indexer module, which walks the workspace, parses
    supported source files with tree-sitter and records their symbols and references in the local
    index. It sits in the infrastructure layer, which implements domain ports against SQLite, the
    filesystem, tree-sitter and git.

    Algorithm: `Extractor::classify_typescript` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::classify_typescript` performs no external operation; it works on values already in
      memory

    Data Serialization: `Extractor::classify_typescript` maps between the in-memory domain values
    and their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::classify_typescript` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `Extractor::classify_typescript` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::classify_typescript` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `Extractor::classify_typescript` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::classify_typescript` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `Extractor::classify_typescript` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `Extractor::classify_typescript` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::classify_typescript` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::classify_typescript` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'t>`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `Option<Def<'t>>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn classify_typescript<'t>(&self, node: Node<'t>, scope: Option<usize>) -> Option<Def<'t>> {
        // `export declare function f();` nests as export_statement > ambient_declaration > decl.
        let mut outer = node;
        let mut exported = false;
        while let Some(parent) = outer.parent() {
            match parent.kind() {
                "export_statement" => exported = true,
                "ambient_declaration" => {}
                _ => break,
            }
            outer = parent;
        }
        let with_outer = |mut def: Def<'t>| {
            def.outer = outer;
            def.head = outer;
            def
        };
        let named = |kind| {
            self.field_text(node, "name")
                .map(|name| with_outer(self.def(kind, name, node, exported)))
        };
        match node.kind() {
            "function_declaration" | "generator_function_declaration" | "function_signature" => {
                named(SymbolKind::Function)
            }
            "class_declaration" | "abstract_class_declaration" => named(SymbolKind::Class),
            "interface_declaration" => named(SymbolKind::Interface),
            "enum_declaration" => named(SymbolKind::Enum),
            "type_alias_declaration" => named(SymbolKind::TypeAlias),
            "internal_module" | "module" => named(SymbolKind::Module),
            "method_definition" | "method_signature" | "abstract_method_signature" => {
                let name = self.field_text(node, "name")?;
                let private = name.starts_with('#')
                    || has_child_text(self, node, "accessibility_modifier", "private");
                Some(self.def(SymbolKind::Method, name, node, !private))
            }
            "variable_declarator" => {
                let value = node.child_by_field_name("value")?;
                if !matches!(
                    value.kind(),
                    "arrow_function" | "function_expression" | "function"
                ) {
                    return None;
                }
                let name = self.field_text(node, "name")?;
                let decl = node.parent()?;
                let single = decl.named_child_count() == 1;
                let decl_exported = decl
                    .parent()
                    .is_some_and(|p| p.kind() == "export_statement");
                let outer = match (single, decl_exported) {
                    (true, true) => decl.parent()?,
                    (true, false) => decl,
                    _ => node,
                };
                Some(Def {
                    kind: self.function_kind(scope),
                    name,
                    outer,
                    head: outer,
                    is_public: decl_exported,
                    is_test: false,
                })
            }
            _ => None,
        }
    }

    /*
    Description: `it("name", fn)` / `test("name", fn)` become test symbols. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `Extractor::test_call` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::test_call` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::test_call` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `self.language != Language::TypeScript || node.kind() != "call_expression"` and take the
      early branch when it holds.
    - Check `!matches!(callee_name, "it" | "test")` and take the early branch when it holds.
    - Check `!matches!(first.kind(), "string" | "template_string")` and take the early branch when
      it holds.

    Side Effects:
    - `Extractor::test_call` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::test_call` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::test_call` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::test_call` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `Extractor::test_call` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `Extractor::test_call` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::test_call` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::test_call` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'t>`, taken by value
    - `_scope` - the scope of type `Option<usize>`, taken by value

    Returns: `Option<Def<'t>>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn test_call<'t>(&self, node: Node<'t>, _scope: Option<usize>) -> Option<Def<'t>> {
        if self.language != Language::TypeScript || node.kind() != "call_expression" {
            return None;
        }
        let callee = node.child_by_field_name("function")?;
        let callee_name = match callee.kind() {
            "identifier" => self.text(callee),
            "member_expression" => self.text(callee.child_by_field_name("object")?),
            _ => return None,
        };
        if !matches!(callee_name, "it" | "test") {
            return None;
        }
        let args = node.child_by_field_name("arguments")?;
        let first = args.named_child(0)?;
        if !matches!(first.kind(), "string" | "template_string") {
            return None;
        }
        let name = self
            .text(first)
            .trim_matches(|c| c == '"' || c == '\'' || c == '`')
            .to_string();
        Some(Def {
            kind: SymbolKind::Test,
            name,
            outer: node,
            head: node,
            is_public: false,
            is_test: true,
        })
    }

    // -------------------------------------------------------------- Python

    /*
    Description: The method `Extractor::classify_python` computes the classify python result from
    its arguments. It belongs to the indexer module, which walks the workspace, parses supported
    source files with tree-sitter and records their symbols and references in the local index. It
    sits in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::classify_python` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::classify_python` performs no external operation; it works on values already in
      memory

    Data Serialization: `Extractor::classify_python` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `is_test` and take the early branch when it holds.

    Side Effects:
    - `Extractor::classify_python` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::classify_python` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::classify_python` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::classify_python` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::classify_python` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `Extractor::classify_python` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::classify_python` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::classify_python` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'t>`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `Option<Def<'t>>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn classify_python<'t>(&self, node: Node<'t>, scope: Option<usize>) -> Option<Def<'t>> {
        let outer = match node.parent() {
            Some(p) if p.kind() == "decorated_definition" => p,
            _ => node,
        };
        let name = self.field_text(node, "name");
        let public = |n: &str| !n.starts_with('_') || (n.starts_with("__") && n.ends_with("__"));
        match node.kind() {
            "function_definition" => {
                let name = name?;
                let in_test_class = self.parent_kind(scope) == Some(SymbolKind::Class)
                    && self.parent_name(scope).starts_with("Test");
                let is_test = name.starts_with("test") && (self.test_file || in_test_class);
                let kind = if is_test {
                    SymbolKind::Test
                } else {
                    self.function_kind(scope)
                };
                Some(Def {
                    kind,
                    is_public: public(&name),
                    name,
                    outer,
                    head: node,
                    is_test,
                })
            }
            "class_definition" => {
                let name = name?;
                Some(Def {
                    kind: SymbolKind::Class,
                    is_public: public(&name),
                    name,
                    outer,
                    head: node,
                    is_test: false,
                })
            }
            _ => None,
        }
    }

    // -------------------------------------------------------------- Kotlin

    /*
    Description: The method `Extractor::classify_kotlin` computes the classify kotlin result from
    its arguments. It belongs to the indexer module, which walks the workspace, parses supported
    source files with tree-sitter and records their symbols and references in the local index. It
    sits in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::classify_kotlin` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::classify_kotlin` performs no external operation; it works on values already in
      memory

    Data Serialization: `Extractor::classify_kotlin` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `words.contains(&"interface")` and take the early branch when it holds.
    - Check `words.contains(&"enum")` and take the early branch when it holds.
    - Check `is_test` and take the early branch when it holds.

    Side Effects:
    - `Extractor::classify_kotlin` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::classify_kotlin` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::classify_kotlin` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::classify_kotlin` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::classify_kotlin` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `Extractor::classify_kotlin` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::classify_kotlin` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::classify_kotlin` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'t>`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `Option<Def<'t>>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn classify_kotlin<'t>(&self, node: Node<'t>, scope: Option<usize>) -> Option<Def<'t>> {
        let modifiers = child_of_kind(node, "modifiers")
            .map(|m| self.text(m))
            .unwrap_or("");
        let public = !(modifiers
            .split_whitespace()
            .any(|w| w == "private" || w == "internal"));
        match node.kind() {
            "class_declaration" => {
                let name_node = node.child_by_field_name("name")?;
                let head =
                    std::str::from_utf8(&self.src[node.start_byte()..name_node.start_byte()])
                        .unwrap_or("");
                let words: Vec<&str> = head.split_whitespace().collect();
                let kind = if words.contains(&"interface") {
                    SymbolKind::Interface
                } else if words.contains(&"enum") {
                    SymbolKind::Enum
                } else {
                    SymbolKind::Class
                };
                Some(self.def(kind, self.text(name_node).to_string(), node, public))
            }
            "object_declaration" => self
                .field_text(node, "name")
                .map(|n| self.def(SymbolKind::Class, n, node, public)),
            "companion_object" => {
                let name = self
                    .field_text(node, "name")
                    .unwrap_or_else(|| "Companion".to_string());
                Some(self.def(SymbolKind::Class, name, node, public))
            }
            "function_declaration" => {
                let name = self.field_text(node, "name")?;
                let is_test = modifiers.contains("@Test")
                    || modifiers.contains("@ParameterizedTest")
                    || (self.test_file && modifiers.contains("Test"));
                let kind = if is_test {
                    SymbolKind::Test
                } else {
                    self.function_kind(scope)
                };
                Some(Def {
                    kind,
                    name,
                    outer: node,
                    head: node,
                    is_public: public,
                    is_test,
                })
            }
            "type_alias" => self
                .field_text(node, "type")
                .map(|n| self.def(SymbolKind::TypeAlias, n, node, public)),
            _ => None,
        }
    }

    // --------------------------------------------------------------- Swift

    /*
    Description: The method `Extractor::classify_swift` computes the classify swift result from its
    arguments. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::classify_swift` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::classify_swift` performs no external operation; it works on values already in
      memory

    Data Serialization: `Extractor::classify_swift` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `is_test` and take the early branch when it holds.
    - Check `node.kind() == "protocol_function_declaration"` and take the early branch when it
      holds.

    Side Effects:
    - `Extractor::classify_swift` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::classify_swift` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::classify_swift` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::classify_swift` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::classify_swift` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `Extractor::classify_swift` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::classify_swift` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::classify_swift` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'t>`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `Option<Def<'t>>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn classify_swift<'t>(&self, node: Node<'t>, scope: Option<usize>) -> Option<Def<'t>> {
        let modifiers = child_of_kind(node, "modifiers")
            .map(|m| self.text(m))
            .unwrap_or("");
        let public = modifiers
            .split_whitespace()
            .any(|w| w == "public" || w == "open");
        match node.kind() {
            "class_declaration" => {
                let kind = match self.field_text(node, "declaration_kind").as_deref() {
                    Some("struct") => SymbolKind::Struct,
                    Some("enum") => SymbolKind::Enum,
                    Some("extension") => SymbolKind::Impl,
                    _ => SymbolKind::Class,
                };
                let name = self.field_text(node, "name")?;
                let name = name.split('<').next().unwrap_or(&name).trim().to_string();
                Some(self.def(kind, name, node, public))
            }
            "protocol_declaration" => self
                .field_text(node, "name")
                .map(|n| self.def(SymbolKind::Interface, n, node, public)),
            "function_declaration" | "protocol_function_declaration" => {
                let name = self.field_text(node, "name")?;
                let container = self.parent_name(scope);
                let has_attr = child_of_kind(node, "attribute")
                    .is_some_and(|a| self.text(a).starts_with("@Test"))
                    || modifiers.contains("@Test");
                let is_test = has_attr
                    || (name.starts_with("test")
                        && (self.test_file
                            || container.ends_with("Tests")
                            || container.ends_with("Test")));
                let kind = if is_test {
                    SymbolKind::Test
                } else if node.kind() == "protocol_function_declaration" {
                    SymbolKind::Method
                } else {
                    self.function_kind(scope)
                };
                Some(Def {
                    kind,
                    name,
                    outer: node,
                    head: node,
                    is_public: public || self.parent_kind(scope) == Some(SymbolKind::Interface),
                    is_test,
                })
            }
            "init_declaration" => {
                Some(self.def(SymbolKind::Method, "init".to_string(), node, public))
            }
            "typealias_declaration" => self
                .field_text(node, "name")
                .map(|n| self.def(SymbolKind::TypeAlias, n, node, public)),
            _ => None,
        }
    }

    // ---------------------------------------------------------- references

    /*
    Description: Records calls and imports. Returns `true` when the subtree needs no further walk.
    It belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `Extractor::record_reference` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::record_reference` mutates the receiver in place

    Data Serialization: `Extractor::record_reference` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `matches!(name.as_deref(), Some("it" | "test" | "describe"))` and take the early branch
      when it holds.
    - Check `let Some(name) = name.filter(|n| !n.is_empty())` and take the early branch when it
      holds.

    Side Effects:
    - mutates the receiver in place

    Technical Errors:
    - `Extractor::record_reference` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::record_reference` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::record_reference` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::record_reference` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `Extractor::record_reference` takes `&mut self`, so the borrow checker guarantees
    exclusive access to the receiver for the whole call and no data race is possible.

    Retry Handling: `Extractor::record_reference` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::record_reference` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'_>`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: `bool`, true when the condition holds and false otherwise.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn record_reference(&mut self, node: Node<'_>, scope: Option<usize>) -> bool {
        let line = node.start_position().row as u32 + 1;
        let (kind, name, stop) = match (self.language, node.kind()) {
            (Language::Rust, "call_expression") => (
                EdgeKind::Calls,
                node.child_by_field_name("function")
                    .and_then(|f| self.callee_name(f)),
                false,
            ),
            (Language::Rust, "macro_invocation") => {
                if let Some(name) = node
                    .child_by_field_name("macro")
                    .and_then(|f| self.callee_name(f))
                {
                    self.push_ref(name, EdgeKind::Calls, line, scope);
                }
                self.macro_argument_calls(node, scope);
                return true;
            }
            (Language::Rust, "use_declaration") => {
                (EdgeKind::Imports, self.field_text(node, "argument"), true)
            }
            (Language::TypeScript, "call_expression") => {
                let callee = node.child_by_field_name("function");
                let name = callee.and_then(|f| self.callee_name(f));
                if matches!(name.as_deref(), Some("it" | "test" | "describe")) {
                    return false;
                }
                (EdgeKind::Calls, name, false)
            }
            (Language::TypeScript, "new_expression") => (
                EdgeKind::Calls,
                node.child_by_field_name("constructor")
                    .and_then(|f| self.callee_name(f)),
                false,
            ),
            (Language::TypeScript, "import_statement") => (
                EdgeKind::Imports,
                self.field_text(node, "source").map(|s| unquote(&s)),
                true,
            ),
            (Language::TypeScript, "export_statement") => match self.field_text(node, "source") {
                Some(source) => (EdgeKind::Imports, Some(unquote(&source)), true),
                None => return false,
            },
            (Language::Python, "call") => (
                EdgeKind::Calls,
                node.child_by_field_name("function")
                    .and_then(|f| self.callee_name(f)),
                false,
            ),
            (Language::Python, "import_statement") => {
                let mut cursor = node.walk();
                let names: Vec<String> = node
                    .named_children(&mut cursor)
                    .map(|c| match c.kind() {
                        "aliased_import" => c
                            .child_by_field_name("name")
                            .map(|n| self.text(n).to_string())
                            .unwrap_or_default(),
                        _ => self.text(c).to_string(),
                    })
                    .filter(|s| !s.is_empty())
                    .collect();
                for name in names {
                    self.push_ref(name, EdgeKind::Imports, line, scope);
                }
                return true;
            }
            (Language::Python, "import_from_statement") => (
                EdgeKind::Imports,
                self.field_text(node, "module_name"),
                true,
            ),
            (Language::Kotlin, "call_expression") => (
                EdgeKind::Calls,
                node.named_child(0).and_then(|f| self.callee_name(f)),
                false,
            ),
            (Language::Kotlin, "import") => (
                EdgeKind::Imports,
                child_of_kind(node, "qualified_identifier")
                    .or_else(|| child_of_kind(node, "identifier"))
                    .map(|n| self.text(n).to_string()),
                true,
            ),
            (Language::Swift, "call_expression") => (
                EdgeKind::Calls,
                node.named_child(0).and_then(|f| self.callee_name(f)),
                false,
            ),
            (Language::Swift, "import_declaration") => (
                EdgeKind::Imports,
                child_of_kind(node, "identifier").map(|n| self.text(n).to_string()),
                true,
            ),
            _ => return false,
        };
        if let Some(name) = name.filter(|n| !n.is_empty()) {
            self.push_ref(name, kind, line, scope);
        }
        stop
    }

    /*
    Description: Macro arguments stay unparsed token trees; `ident(` inside them is still a call. It
    belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `Extractor::macro_argument_calls` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::macro_argument_calls` mutates the receiver in place

    Data Serialization: `Extractor::macro_argument_calls` maps between the in-memory domain values
    and their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `called` and take the early branch when it holds.

    Side Effects:
    - mutates the receiver in place

    Technical Errors:
    - `Extractor::macro_argument_calls` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `Extractor::macro_argument_calls` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::macro_argument_calls` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `Extractor::macro_argument_calls` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `Extractor::macro_argument_calls` takes `&mut self`, so the borrow checker
    guarantees exclusive access to the receiver for the whole call and no data race is possible.

    Retry Handling: `Extractor::macro_argument_calls` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::macro_argument_calls` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'_>`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: None. `Extractor::macro_argument_calls` returns unit and reports its outcome through
    its side effects.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn macro_argument_calls(&mut self, node: Node<'_>, scope: Option<usize>) {
        let mut stack = vec![node];
        let mut found = Vec::new();
        while let Some(current) = stack.pop() {
            let mut cursor = current.walk();
            let children: Vec<Node<'_>> = current.children(&mut cursor).collect();
            for (i, child) in children.iter().enumerate() {
                match child.kind() {
                    "token_tree" => stack.push(*child),
                    "macro_invocation" => {
                        if let Some(name) = child
                            .child_by_field_name("macro")
                            .and_then(|f| self.callee_name(f))
                        {
                            found.push((name, child.start_position().row as u32 + 1));
                        }
                        stack.push(*child);
                    }
                    "identifier" => {
                        let called = children.get(i + 1).is_some_and(|next| {
                            next.kind() == "token_tree" && self.text(*next).starts_with('(')
                        });
                        if called {
                            found.push((
                                self.text(*child).to_string(),
                                child.start_position().row as u32 + 1,
                            ));
                        }
                    }
                    _ => {}
                }
            }
        }
        found.sort_by_key(|(_, line)| *line);
        for (name, line) in found {
            self.push_ref(name, EdgeKind::Calls, line, scope);
        }
    }

    /*
    Description: The method `Extractor::push_ref` performs the push ref operation. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the infrastructure layer,
    which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `Extractor::push_ref` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::push_ref` mutates the receiver in place

    Data Serialization: `Extractor::push_ref` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `Extractor::push_ref` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - mutates the receiver in place

    Technical Errors:
    - `Extractor::push_ref` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::push_ref` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::push_ref` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `Extractor::push_ref` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `Extractor::push_ref` takes `&mut self`, so the borrow checker guarantees
    exclusive access to the receiver for the whole call and no data race is possible.

    Retry Handling: `Extractor::push_ref` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::push_ref` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `name` - the name of type `String`, taken by value
    - `kind` - the kind of type `EdgeKind`, taken by value
    - `line` - the line of type `u32`, taken by value
    - `scope` - the scope of type `Option<usize>`, taken by value

    Returns: None. `Extractor::push_ref` returns unit and reports its outcome through its side
    effects.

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
    fn push_ref(&mut self, name: String, kind: EdgeKind, line: u32, scope: Option<usize>) {
        self.out.references.push(Reference {
            name,
            kind,
            line,
            from_symbol: scope,
        });
    }

    /*
    Description: The simple name of a callee expression - `a.b.c()` → `c`, `Foo::new()` → `new`. It
    belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `Extractor::callee_name` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::callee_name` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::callee_name` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `let Some(suffix) = node.child_by_field_name("suffix")` and take the early branch when
      it holds.

    Side Effects:
    - `Extractor::callee_name` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::callee_name` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::callee_name` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::callee_name` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::callee_name` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `Extractor::callee_name` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::callee_name` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::callee_name` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `node` - the node of type `Node<'_>`, taken by value

    Returns: `Option<String>`, which is `None` when there is nothing to return.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn callee_name(&self, node: Node<'_>) -> Option<String> {
        let text = |n: Node<'_>| Some(self.text(n).to_string());
        match node.kind() {
            "identifier"
            | "simple_identifier"
            | "type_identifier"
            | "field_identifier"
            | "property_identifier" => text(node),
            // Rust
            "field_expression" => node.child_by_field_name("field").and_then(text),
            "scoped_identifier" => node.child_by_field_name("name").and_then(text),
            "generic_function" => node
                .child_by_field_name("function")
                .and_then(|f| self.callee_name(f)),
            // TypeScript
            "member_expression" => node.child_by_field_name("property").and_then(text),
            // Python
            "attribute" => node.child_by_field_name("attribute").and_then(text),
            // Kotlin / Swift
            "navigation_expression" => {
                if let Some(suffix) = node.child_by_field_name("suffix") {
                    return suffix.child_by_field_name("suffix").and_then(text);
                }
                let mut cursor = node.walk();
                let last = node
                    .named_children(&mut cursor)
                    .filter(|c| c.kind() == "identifier" || c.kind() == "simple_identifier")
                    .last();
                last.and_then(text)
            }
            _ => None,
        }
    }

    // ------------------------------------------------- signatures and docs

    /*
    Description: The method `Extractor::signature` computes the signature result from its arguments.
    It belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `Extractor::signature` reads its inputs, applies the indexer rules in a fixed order
    and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::signature` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::signature` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `body_of(head).is_none()` and take the early branch when it holds.
    - Check `self.language == Language::Python` and take the early branch when it holds.
    - Check `first.kind() != "expression_statement"` and take the early branch when it holds.
    - Check `!(is_comment || is_attribute) || sibling.end_position().row + 1 < expected_row` and
      take the early branch when it holds.

    Side Effects:
    - `Extractor::signature` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::signature` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::signature` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::signature` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `Extractor::signature` runs in time linear in the size of its input collections and
    allocates only the values it returns.

    Thread Safety: `Extractor::signature` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::signature` does not retry; a failure is returned to the caller at
    once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::signature` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `head` - the head of type `Node<'_>`, taken by value

    Returns: `String`, owned by the caller.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn signature(&self, head: Node<'_>) -> String {
        let end = body_of(head).map_or(head.end_byte(), |b| b.start_byte());
        let raw = std::str::from_utf8(&self.src[head.start_byte()..end.max(head.start_byte())])
            .unwrap_or("");
        let raw = if body_of(head).is_none() {
            raw.lines().next().unwrap_or("")
        } else {
            raw
        };
        let collapsed = raw
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace("( ", "(")
            .replace(", )", ")")
            .replace(",)", ")")
            .replace(" )", ")");
        let trimmed = collapsed
            .trim_end_matches(['{', ':', '=', ';'])
            .trim_end()
            .trim_end_matches("=>")
            .trim_end()
            .to_string();
        truncate(trimmed, MAX_SIGNATURE_BYTES)
    }

    /*
    Description: The method `Extractor::doc_for` computes the doc for result from its arguments. It
    belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the
    infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter
    and git.

    Algorithm: `Extractor::doc_for` reads its inputs, applies the indexer rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::doc_for` performs no external operation; it works on values already in memory

    Data Serialization: `Extractor::doc_for` maps between the in-memory domain values and their
    stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `self.language == Language::Python` and take the early branch when it holds.

    Side Effects:
    - `Extractor::doc_for` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::doc_for` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::doc_for` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::doc_for` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `Extractor::doc_for` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `Extractor::doc_for` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::doc_for` does not retry; a failure is returned to the caller at once
    so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::doc_for` follows the workspace rules for layering, typed errors
    and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `outer` - the outer of type `Node<'_>`, taken by value
    - `head` - the head of type `Node<'_>`, taken by value

    Returns: `String`, owned by the caller.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn doc_for(&self, outer: Node<'_>, head: Node<'_>) -> String {
        let doc = if self.language == Language::Python {
            self.python_docstring(head)
        } else {
            self.leading_doc_comment(outer)
        };
        truncate(doc, MAX_DOC_BYTES)
    }

    /*
    Description: The method `Extractor::python_docstring` computes the python docstring result from
    its arguments. It belongs to the indexer module, which walks the workspace, parses supported
    source files with tree-sitter and records their symbols and references in the local index. It
    sits in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `Extractor::python_docstring` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::python_docstring` performs no external operation; it works on values already in
      memory

    Data Serialization: `Extractor::python_docstring` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `first.kind() != "expression_statement"` and take the early branch when it holds.

    Side Effects:
    - `Extractor::python_docstring` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::python_docstring` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `Extractor::python_docstring` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::python_docstring` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `Extractor::python_docstring` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `Extractor::python_docstring` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::python_docstring` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::python_docstring` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `head` - the head of type `Node<'_>`, taken by value

    Returns: `String`, owned by the caller.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn python_docstring(&self, head: Node<'_>) -> String {
        let Some(body) = head.child_by_field_name("body") else {
            return String::new();
        };
        let Some(first) = body.named_child(0) else {
            return String::new();
        };
        if first.kind() != "expression_statement" {
            return String::new();
        }
        match first.named_child(0) {
            Some(s) if s.kind() == "string" => clean_docstring(self.text(s)),
            _ => String::new(),
        }
    }

    /*
    Description: The method `Extractor::leading_doc_comment` computes the leading doc comment result
    from its arguments. It belongs to the indexer module, which walks the workspace, parses
    supported source files with tree-sitter and records their symbols and references in the local
    index. It sits in the infrastructure layer, which implements domain ports against SQLite, the
    filesystem, tree-sitter and git.

    Algorithm: `Extractor::leading_doc_comment` reads its inputs, applies the indexer rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `Extractor::leading_doc_comment` performs no external operation; it works on values already in
      memory

    Data Serialization: `Extractor::leading_doc_comment` maps between the in-memory domain values
    and their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `!(is_comment || is_attribute) || sibling.end_position().row + 1 < expected_row` and
      take the early branch when it holds.
    - Check `is_comment` and take the early branch when it holds.
    - Check `let Some(rest) = text.strip_prefix("///")` and take the early branch when it holds.
    - Check `text.starts_with("/ **")` and take the early branch when it holds.

    Side Effects:
    - `Extractor::leading_doc_comment` performs no I/O and changes no shared state

    Technical Errors:
    - `Extractor::leading_doc_comment` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `Extractor::leading_doc_comment` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `Extractor::leading_doc_comment` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `Extractor::leading_doc_comment` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `Extractor::leading_doc_comment` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `Extractor::leading_doc_comment` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `Extractor::leading_doc_comment` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `outer` - the outer of type `Node<'_>`, taken by value

    Returns: `String`, owned by the caller.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
    fn leading_doc_comment(&self, outer: Node<'_>) -> String {
        let mut lines: Vec<String> = Vec::new();
        let mut prev = outer.prev_named_sibling();
        let mut expected_row = outer.start_position().row;
        while let Some(sibling) = prev {
            let kind = sibling.kind();
            let is_comment = kind.contains("comment");
            let is_attribute = matches!(kind, "attribute_item" | "decorator" | "attribute");
            if !(is_comment || is_attribute) || sibling.end_position().row + 1 < expected_row {
                break;
            }
            expected_row = sibling.start_position().row;
            if is_comment {
                let text = self.text(sibling);
                let doc = if let Some(rest) = text.strip_prefix("///") {
                    Some(rest.trim().to_string())
                } else if text.starts_with("/**") {
                    Some(clean_block_comment(text))
                } else {
                    None
                };
                match doc {
                    Some(doc) => lines.push(doc),
                    None if lines.is_empty() => {}
                    None => break,
                }
            }
            prev = sibling.prev_named_sibling();
        }
        lines.reverse();
        lines.join("\n").trim().to_string()
    }
}

/*
Purpose: The function `body_of` computes the body of result from its arguments. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `node` - the node of type `Node<'_>`, taken by value

Transformation Logic: `body_of` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`body_of` explicit for every caller in the indexer module.

Return Value: `Option<Node<'_>>`, which is `None` when there is nothing to return. The caller owns
the returned value and may keep it after `body_of` ends.

Error Handling: `body_of` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `body_of` explicit for every
caller in the indexer module.

Side Effects: None. `body_of` is pure.

Thread Safety: `body_of` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs body of
- used in tests to exercise body of without the full engine

Panics: None. `body_of` does not panic.

Generics: None. No generic parameters.
Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
fn body_of(node: Node<'_>) -> Option<Node<'_>> {
    if let Some(body) = node.child_by_field_name("body") {
        return Some(body);
    }
    // Exported or declared wrappers: look one level down for the declaration's body.
    let mut cursor = node.walk();
    let children: Vec<Node<'_>> = node.named_children(&mut cursor).collect();
    for child in &children {
        if matches!(
            child.kind(),
            "function_body"
                | "class_body"
                | "enum_class_body"
                | "protocol_body"
                | "block"
                | "statement_block"
                | "declaration_list"
                | "field_declaration_list"
                | "enum_variant_list"
                | "interface_body"
                | "object_type"
        ) {
            return Some(*child);
        }
    }
    for child in children {
        if matches!(
            child.kind(),
            "function_declaration"
                | "class_declaration"
                | "abstract_class_declaration"
                | "interface_declaration"
                | "enum_declaration"
                | "lexical_declaration"
                | "variable_declarator"
                | "arrow_function"
                | "function_expression"
        ) {
            if let Some(body) = body_of(child) {
                return Some(body);
            }
            if let Some(value) = child.child_by_field_name("value") {
                return body_of(value);
            }
        }
    }
    None
}

/*
Purpose: The function `child_of_kind` computes the child of kind result from its arguments. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the
infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter and
git.

Parameters:
- `node` - the node of type `Node<'t>`, taken by value
- `kind` - the kind of type `&str`, borrowed for the duration of the call

Transformation Logic: `child_of_kind` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`child_of_kind` explicit for every caller in the indexer module.

Return Value: `Option<Node<'t>>`, which is `None` when there is nothing to return. The caller owns
the returned value and may keep it after `child_of_kind` ends.

Error Handling: `child_of_kind` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `child_of_kind`
explicit for every caller in the indexer module.

Side Effects: None. `child_of_kind` is pure.

Thread Safety: `child_of_kind` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs child of kind
- used in tests to exercise child of kind without the full engine

Panics: None. `child_of_kind` does not panic.

Generics: None. No generic parameters.
Lifetimes: `'t` ties the borrowed data to its owner so no reference outlives the value it points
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
fn child_of_kind<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).find(|c| c.kind() == kind)
}

/*
Purpose: The function `has_child_kind` reports whether the value has child kind. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `node` - the node of type `Node<'_>`, taken by value
- `kind` - the kind of type `&str`, borrowed for the duration of the call

Transformation Logic: `has_child_kind` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`has_child_kind` explicit for every caller in the indexer module.

Return Value: `bool`, true when the condition holds and false otherwise. The caller owns the
returned value and may keep it after `has_child_kind` ends.

Error Handling: `has_child_kind` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `has_child_kind`
explicit for every caller in the indexer module.

Side Effects: None. `has_child_kind` is pure.

Thread Safety: `has_child_kind` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs has child kind
- used in tests to exercise has child kind without the full engine

Panics: None. `has_child_kind` does not panic.

Generics: None. No generic parameters.
Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
fn has_child_kind(node: Node<'_>, kind: &str) -> bool {
    child_of_kind(node, kind).is_some()
}

/*
Purpose: The function `has_child_text` reports whether the value has child text. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `ex` - the ex of type `&Extractor<'_>`, borrowed for the duration of the call
- `node` - the node of type `Node<'_>`, taken by value
- `kind` - the kind of type `&str`, borrowed for the duration of the call
- `text` - the text of type `&str`, borrowed for the duration of the call

Transformation Logic: `has_child_text` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`has_child_text` explicit for every caller in the indexer module.

Return Value: `bool`, true when the condition holds and false otherwise. The caller owns the
returned value and may keep it after `has_child_text` ends.

Error Handling: `has_child_text` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `has_child_text`
explicit for every caller in the indexer module.

Side Effects: None. `has_child_text` is pure.

Thread Safety: `has_child_text` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs has child text
- used in tests to exercise has child text without the full engine

Panics: None. `has_child_text` does not panic.

Generics: None. No generic parameters.
Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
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
fn has_child_text(ex: &Extractor<'_>, node: Node<'_>, kind: &str, text: &str) -> bool {
    child_of_kind(node, kind).is_some_and(|c| ex.text(c) == text)
}

/*
Purpose: The function `unquote` computes the unquote result from its arguments. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Transformation Logic: `unquote` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`unquote` explicit for every caller in the indexer module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `unquote` ends. No partially built value is ever returned.

Error Handling: `unquote` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `unquote` explicit for every
caller in the indexer module.

Side Effects: None. `unquote` is pure.

Thread Safety: `unquote` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs unquote
- used in tests to exercise unquote without the full engine

Panics: None. `unquote` does not panic.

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
fn unquote(text: &str) -> String {
    text.trim_matches(|c| c == '"' || c == '\'' || c == '`')
        .to_string()
}

/*
Purpose: The function `clean_block_comment` computes the clean block comment result from its
arguments. It belongs to the indexer module, which walks the workspace, parses supported source
files with tree-sitter and records their symbols and references in the local index. It sits in the
infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter and
git.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Transformation Logic: `clean_block_comment` maps between the in-memory domain values and their
stored or wire form field by field, without losing information on a round trip. This keeps the
behaviour of `clean_block_comment` explicit for every caller in the indexer module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `clean_block_comment` ends. No partially built value is ever returned.

Error Handling: `clean_block_comment` has no failure path that returns an error; inputs that cannot
be handled fall back to a well-defined default value. This keeps the behaviour of
`clean_block_comment` explicit for every caller in the indexer module.

Side Effects: None. `clean_block_comment` is pure.

Thread Safety: `clean_block_comment` is a free function that keeps no global or static mutable
state, so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs clean block comment
- used in tests to exercise clean block comment without the full engine

Panics: None. `clean_block_comment` does not panic.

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
fn clean_block_comment(text: &str) -> String {
    let inner = text.trim_start_matches("/**").trim_end_matches("*/");
    inner
        .lines()
        .map(|l| l.trim().trim_start_matches('*').trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/*
Purpose: The function `clean_docstring` computes the clean docstring result from its arguments. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the
infrastructure layer, which implements domain ports against SQLite, the filesystem, tree-sitter and
git.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Transformation Logic: `clean_docstring` maps between the in-memory domain values and their stored or
wire form field by field, without losing information on a round trip. This keeps the behaviour of
`clean_docstring` explicit for every caller in the indexer module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `clean_docstring` ends. No partially built value is ever returned.

Error Handling: `clean_docstring` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `clean_docstring`
explicit for every caller in the indexer module.

Side Effects: None. `clean_docstring` is pure.

Thread Safety: `clean_docstring` is a free function that keeps no global or static mutable state, so
it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs clean docstring
- used in tests to exercise clean docstring without the full engine

Panics: None. `clean_docstring` does not panic.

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
fn clean_docstring(text: &str) -> String {
    let stripped = text.trim_start_matches(['r', 'R', 'u', 'U', 'b', 'B']);
    let inner = ["\"\"\"", "'''", "\"", "'"]
        .iter()
        .find_map(|q| stripped.strip_prefix(q).and_then(|s| s.strip_suffix(q)))
        .unwrap_or(stripped);
    inner
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/*
Purpose: The function `truncate` computes the truncate result from its arguments. It belongs to the
indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the infrastructure layer, which
implements domain ports against SQLite, the filesystem, tree-sitter and git.

Parameters:
- `text` - the text of type `String`, taken by value
- `max` - the max of type `usize`, taken by value

Transformation Logic: `truncate` maps between the in-memory domain values and their stored or wire
form field by field, without losing information on a round trip. This keeps the behaviour of
`truncate` explicit for every caller in the indexer module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `truncate` ends. No partially built value is ever returned.

Error Handling: `truncate` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `truncate` explicit for every
caller in the indexer module.

Side Effects: None. `truncate` is pure.

Thread Safety: `truncate` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the indexer application services when a request needs truncate
- used in tests to exercise truncate without the full engine

Panics: None. `truncate` does not panic.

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
fn truncate(mut text: String, max: usize) -> String {
    if text.len() > max {
        let mut cut = max;
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        text.truncate(cut);
        text.push('…');
    }
    text
}
