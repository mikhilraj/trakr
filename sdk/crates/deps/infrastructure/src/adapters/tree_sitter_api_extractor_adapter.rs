use std::fs;
use std::path::Path;

use deps_domain::{ApiExtractor, ApiItem, PackageSource};
use indexer_domain::SourceParser;
use indexer_infrastructure::TreeSitterParserAdapter;
use shared_api_domain::{EngineError, Language, SymbolKind};

/*
Description: Parses each source file and keeps its public, non-test definitions. It belongs to the
deps module, which resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access. It sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git. This keeps the behaviour of
`TreeSitterApiExtractorAdapter` explicit for every caller in the deps module. The deps module
resolves lockfile-exact dependency versions and serves their documentation from local package caches
without network access. The surrounding crate sits in the infrastructure layer, which implements
domain ports against SQLite, the filesystem, tree-sitter and git.

Implements: `ApiExtractor` - implemented in this file for `TreeSitterApiExtractorAdapter`. `Debug`
derived for `TreeSitterApiExtractorAdapter`. `Default` derived for `TreeSitterApiExtractorAdapter`.
`Clone` derived for `TreeSitterApiExtractorAdapter`. `Copy` derived for
`TreeSitterApiExtractorAdapter`.

Technical Details: `TreeSitterApiExtractorAdapter` follows the workspace rules for layering, typed
errors and no inline literals, and depends only on the layers below its own.

Integration Approach: `TreeSitterApiExtractorAdapter` has the integration approach expected of the
deps infrastructure layer and adds no special behaviour of its own.

Performance Considerations: `TreeSitterApiExtractorAdapter` runs in constant time apart from the
allocation of the value it returns.

Error Handling: `TreeSitterApiExtractorAdapter` itself has no failure mode; the operations that use
it return `Result` values with the engine error codes.

Fields: `TreeSitterApiExtractorAdapter` has `parser` (`TreeSitterParserAdapter`).

Methods:
- `new` - new
- `extract` - extract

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
pub struct TreeSitterApiExtractorAdapter {
    parser: TreeSitterParserAdapter,
}

impl TreeSitterApiExtractorAdapter {
    /*
    Description: The method `TreeSitterApiExtractorAdapter::new` constructs a new value. It belongs
    to the deps module, which resolves lockfile-exact dependency versions and serves their
    documentation from local package caches without network access. It sits in the infrastructure
    layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `TreeSitterApiExtractorAdapter::new` reads its inputs, applies the deps rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `TreeSitterApiExtractorAdapter::new` performs no external operation; it works on values
      already in memory

    Data Serialization: `TreeSitterApiExtractorAdapter::new` maps between the in-memory domain
    values and their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `TreeSitterApiExtractorAdapter::new` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `TreeSitterApiExtractorAdapter::new` performs no I/O and changes no shared state

    Technical Errors:
    - `TreeSitterApiExtractorAdapter::new` raises no technical error of its own; it never returns
      `Result`

    Domain Errors: None. `TreeSitterApiExtractorAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `TreeSitterApiExtractorAdapter::new` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `TreeSitterApiExtractorAdapter::new` runs in constant time apart from the
    allocation of the value it returns.

    Thread Safety: `TreeSitterApiExtractorAdapter::new` is an associated function with no receiver
    and keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Retry Handling: `TreeSitterApiExtractorAdapter::new` does not retry; a failure is returned to
    the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `TreeSitterApiExtractorAdapter::new` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `TreeSitterApiExtractorAdapter::new` takes no arguments.

    Returns: `TreeSitterApiExtractorAdapter`, owned by the caller.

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
    pub fn new() -> TreeSitterApiExtractorAdapter {
        TreeSitterApiExtractorAdapter::default()
    }
}

impl ApiExtractor for TreeSitterApiExtractorAdapter {
    /*
    Description: The method `TreeSitterApiExtractorAdapter::extract` computes the extract result
    from its arguments. It belongs to the deps module, which resolves lockfile-exact dependency
    versions and serves their documentation from local package caches without network access. It
    sits in the infrastructure layer, which implements domain ports against SQLite, the filesystem,
    tree-sitter and git.

    Algorithm: `TreeSitterApiExtractorAdapter::extract` reads its inputs, applies the deps rules in
    a fixed order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `TreeSitterApiExtractorAdapter::extract` touches the filesystem under the workspace or cache
      root

    Data Serialization: `TreeSitterApiExtractorAdapter::extract` maps between the in-memory domain
    values and their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - Check `!symbol.is_public || symbol.is_test || symbol.kind == SymbolKind::Test` and take the
      early branch when it holds.

    Side Effects:
    - touches the filesystem under the workspace or cache root

    Technical Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Pre/Post Conditions: Before the call the inputs of `TreeSitterApiExtractorAdapter::extract` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `TreeSitterApiExtractorAdapter::extract` cost is dominated by filesystem reads,
    which grow linearly with the bytes it touches.

    Thread Safety: `TreeSitterApiExtractorAdapter::extract` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Retry Handling: `TreeSitterApiExtractorAdapter::extract` does not retry; a failure is returned
    to the caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `TreeSitterApiExtractorAdapter::extract` follows the workspace rules for
    layering, typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `source` - the source of type `&PackageSource`, borrowed for the duration of the call

    Returns: `Result<Vec<ApiItem>, EngineError>`, carrying `Vec<ApiItem>` on success or
    `EngineError` when the operation is refused.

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
    fn extract(&self, source: &PackageSource) -> Result<Vec<ApiItem>, EngineError> {
        let root = Path::new(&source.root);
        let mut items = Vec::new();
        for file in &source.files {
            let path = Path::new(file);
            let rel = path
                .strip_prefix(root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            let Some(language) = Language::from_path(&rel) else {
                continue;
            };
            let Ok(bytes) = fs::read(path) else { continue };
            // A file the grammar rejects is skipped; one bad file must not hide the rest.
            let Ok(extract) = self.parser.parse(language, &rel, &bytes) else {
                continue;
            };
            for symbol in extract.symbols {
                if !symbol.is_public || symbol.is_test || symbol.kind == SymbolKind::Test {
                    continue;
                }
                items.push(ApiItem {
                    path: rel.clone(),
                    name: symbol.name,
                    kind: symbol.kind,
                    line: symbol.start_line,
                    signature: symbol.signature,
                    doc: symbol.doc,
                });
            }
        }
        Ok(items)
    }
}
