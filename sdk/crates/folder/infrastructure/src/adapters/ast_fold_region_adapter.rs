use folder_domain::{FoldRegion, FoldRegionSource};
use indexer_domain::SourceParser;
use indexer_infrastructure::TreeSitterParserAdapter;
use shared_api_domain::{EngineError, Language};

/*
Description: Derives fold regions and their call names from the Tree-sitter extraction. It belongs
to the folder module, which folds source files into token-budgeted outlines that an agent can expand
back to the exact original text. It sits in the infrastructure layer, which implements domain ports
against SQLite, the filesystem, tree-sitter and git. This keeps the behaviour of
`AstFoldRegionAdapter` explicit for every caller in the folder module. The folder module folds
source files into token-budgeted outlines that an agent can expand back to the exact original text.

Implements: `FoldRegionSource` - implemented in this file for `AstFoldRegionAdapter`. `Debug`
derived for `AstFoldRegionAdapter`. `Default` derived for `AstFoldRegionAdapter`. `Clone` derived
for `AstFoldRegionAdapter`. `Copy` derived for `AstFoldRegionAdapter`.

Technical Details: `AstFoldRegionAdapter` follows the workspace rules for layering, typed errors and
no inline literals, and depends only on the layers below its own.

Integration Approach: `AstFoldRegionAdapter` has the integration approach expected of the folder
infrastructure layer and adds no special behaviour of its own.

Performance Considerations: `AstFoldRegionAdapter` runs in constant time apart from the allocation
of the value it returns.

Error Handling: `AstFoldRegionAdapter` itself has no failure mode; the operations that use it return
`Result` values with the engine error codes.

Fields: `AstFoldRegionAdapter` has `parser` (`TreeSitterParserAdapter`).

Methods:
- `new` - new
- `regions` - regions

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
pub struct AstFoldRegionAdapter {
    parser: TreeSitterParserAdapter,
}

impl AstFoldRegionAdapter {
    /*
    Description: The method `AstFoldRegionAdapter::new` constructs a new value. It belongs to the
    folder module, which folds source files into token-budgeted outlines that an agent can expand
    back to the exact original text. It sits in the infrastructure layer, which implements domain
    ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `AstFoldRegionAdapter::new` reads its inputs, applies the folder rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `AstFoldRegionAdapter::new` performs no external operation; it works on values already in
      memory

    Data Serialization: `AstFoldRegionAdapter::new` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `AstFoldRegionAdapter::new` performs no runtime validation; typed inputs carry every invariant

    Side Effects:
    - `AstFoldRegionAdapter::new` performs no I/O and changes no shared state

    Technical Errors:
    - `AstFoldRegionAdapter::new` raises no technical error of its own; it never returns `Result`

    Domain Errors: None. `AstFoldRegionAdapter::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `AstFoldRegionAdapter::new` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `AstFoldRegionAdapter::new` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `AstFoldRegionAdapter::new` is an associated function with no receiver and keeps
    no global or static mutable state, so concurrent calls with independent arguments are safe.

    Retry Handling: `AstFoldRegionAdapter::new` does not retry; a failure is returned to the caller
    at once so the agent can decide whether to repeat the request.

    Technical Standards: `AstFoldRegionAdapter::new` follows the workspace rules for layering, typed
    errors and no inline literals, and depends only on the layers below its own.

    Parameters: None. `AstFoldRegionAdapter::new` takes no arguments.

    Returns: `AstFoldRegionAdapter`, owned by the caller.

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
    pub fn new() -> AstFoldRegionAdapter {
        AstFoldRegionAdapter::default()
    }
}

impl FoldRegionSource for AstFoldRegionAdapter {
    /*
    Description: The method `AstFoldRegionAdapter::regions` computes the regions result from its
    arguments. It belongs to the folder module, which folds source files into token-budgeted
    outlines that an agent can expand back to the exact original text. It sits in the infrastructure
    layer, which implements domain ports against SQLite, the filesystem, tree-sitter and git.

    Algorithm: `AstFoldRegionAdapter::regions` reads its inputs, applies the folder rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs.

    External Operations:
    - `AstFoldRegionAdapter::regions` performs no external operation; it works on values already in
      memory

    Data Serialization: `AstFoldRegionAdapter::regions` maps between the in-memory domain values and
    their stored or wire form field by field, without losing information on a round trip.

    Validation Steps:
    - `AstFoldRegionAdapter::regions` performs no runtime validation; typed inputs carry every
      invariant

    Side Effects:
    - `AstFoldRegionAdapter::regions` performs no I/O and changes no shared state

    Technical Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Domain Errors:
    - `EngineError` propagated from a fallible call inside the body with the `?` operator

    Pre/Post Conditions: Before the call the inputs of `AstFoldRegionAdapter::regions` are
    well-typed values; after a successful call the result satisfies the invariants of its type and
    the inputs are unchanged.

    Performance: `AstFoldRegionAdapter::regions` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `AstFoldRegionAdapter::regions` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Retry Handling: `AstFoldRegionAdapter::regions` does not retry; a failure is returned to the
    caller at once so the agent can decide whether to repeat the request.

    Technical Standards: `AstFoldRegionAdapter::regions` follows the workspace rules for layering,
    typed errors and no inline literals, and depends only on the layers below its own.

    Parameters:
    - `language` - the language of type `Language`, taken by value
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `source` - the source of type `&[u8]`, borrowed for the duration of the call

    Returns: `Result<Vec<FoldRegion>, EngineError>`, carrying `Vec<FoldRegion>` on success or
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
    fn regions(
        &self,
        language: Language,
        path: &str,
        source: &[u8],
    ) -> Result<Vec<FoldRegion>, EngineError> {
        let extract = self.parser.parse(language, path, source)?;
        Ok(extract
            .symbols
            .iter()
            .enumerate()
            .map(|(i, s)| FoldRegion {
                name: s.name.clone(),
                kind: s.kind,
                signature: s.signature.clone(),
                span: s.span,
                start_line: s.start_line,
                end_line: s.end_line,
                calls: extract
                    .calls_from(i)
                    .into_iter()
                    .map(str::to_string)
                    .collect(),
                container: s.parent.map(|p| extract.symbols[p].name.clone()),
            })
            .collect())
    }
}
