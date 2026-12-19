use shared_api_domain::{ByteSpan, ContentHash};

/*
Purpose: A persisted fold - enough to restore the original bytes and to detect staleness. It belongs
to the folder module, which folds source files into token-budgeted outlines that an agent can expand
back to the exact original text. It sits in the domain layer, which holds pure types and rules and
performs no I/O. This keeps the behaviour of `FoldRecord` explicit for every caller in the folder
module. The folder module folds source files into token-budgeted outlines that an agent can expand
back to the exact original text.

Identity: `FoldRecord` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Belongs To: `FoldRecord` has the belongs to expected of the folder domain layer and adds no special
behaviour of its own.

Business Rules:
- `FoldRecord` keeps the folder module rules in one place so every caller applies them the same way
- `FoldRecord` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Invariants:
- every `FoldRecord` value is built with all of its fields set, so no half-initialised value exists
- `FoldRecord` is changed only through its own methods, which keep its fields consistent

Lifecycle: `FoldRecord` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `FoldRecord` has `id` (`String`), `path` (`String`), `file_hash` (`ContentHash`), `span`
(`ByteSpan`), `start_line` (`u32`), `end_line` (`u32`), `name` (`String`), `signature` (`String`),
`original` (`String`), `stub` (`String`).

Methods:
- `lines` - lines
- `FoldRecord` applies the same rule on every call, independent of call order

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `FoldRecord`
- `Clone` derived for `FoldRecord`
- `PartialEq` derived for `FoldRecord`
- `Eq` derived for `FoldRecord`

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoldRecord {
    /// Content-addressed handle: path, file hash and span.
    pub id: String,
    pub path: String,
    /// Hash of the whole file at fold time.
    pub file_hash: ContentHash,
    pub span: ByteSpan,
    pub start_line: u32,
    pub end_line: u32,
    pub name: String,
    pub signature: String,
    /// The exact bytes the stub replaced.
    pub original: String,
    /// The exact one-line stub written in their place.
    pub stub: String,
}

impl FoldRecord {
    /*
    Purpose: The method `FoldRecord::lines` returns the lines. It belongs to the folder module,
    which folds source files into token-budgeted outlines that an agent can expand back to the exact
    original text. It sits in the domain layer, which holds pure types and rules and performs no
    I/O.

    Algorithm: `FoldRecord::lines` reads its inputs, applies the folder rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied:
    - `FoldRecord::lines` keeps the folder module rules in one place so every caller applies them
      the same way
    - `FoldRecord::lines` stays deterministic for the same inputs so repeated agent requests give
      the same answer

    Validation Steps: None. `FoldRecord::lines` relies on types that are already validated.

    Side Effects: None. `FoldRecord::lines` is pure.

    Domain Errors: None. `FoldRecord::lines` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FoldRecord::lines` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `FoldRecord::lines` runs in constant time apart from the allocation of the value it
    returns.

    Thread Safety: `FoldRecord::lines` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `FoldRecord::lines` keeps the folder module rules in one place so every caller
    applies them the same way. `FoldRecord::lines` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters: None. `FoldRecord::lines` takes no arguments besides the `&self` receiver.

    Returns: `u32`, owned by the caller.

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
    pub fn lines(&self) -> u32 {
        self.end_line - self.start_line + 1
    }
}
