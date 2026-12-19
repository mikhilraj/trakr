use shared_api_domain::Language;
use shared_api_domain::limits::MAX_SOURCE_FILE_BYTES;

/*
Purpose: A file is indexable when its language is one of the five and it is not oversized. It
belongs to the indexer module, which walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index. It sits in the domain
layer, which holds pure types and rules and performs no I/O. This keeps the behaviour of
`FileIsIndexable` explicit for every caller in the indexer module. The indexer module walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Business Rules:
- `FileIsIndexable` keeps the indexer module rules in one place so every caller applies them the
  same way
- `FileIsIndexable` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Evaluation Criteria:
- `FileIsIndexable` performs no runtime validation; typed inputs carry every invariant

Usage Context:
- called by the indexer application services when a request needs file is indexable
- used in tests to exercise file is indexable without the full engine

Composability:
- `FileIsIndexable` keeps the indexer module rules in one place so every caller applies them the
  same way
- `FileIsIndexable` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Fields: `FileIsIndexable` is a unit or tuple struct with no named fields; its meaning comes from the
type itself. This keeps the behaviour of `FileIsIndexable` explicit for every caller in the indexer
module.

Generics: No generic type parameters are declared; every type in the signature of `FileIsIndexable`
is concrete and fixed at compile time.
Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in `FileIsIndexable`
to its receiver or argument.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub struct FileIsIndexable;

impl FileIsIndexable {
    /*
    Purpose: The method `FileIsIndexable::language_of` computes the language of result from its
    arguments. It belongs to the indexer module, which walks the workspace, parses supported source
    files with tree-sitter and records their symbols and references in the local index. It sits in
    the domain layer, which holds pure types and rules and performs no I/O.

    Algorithm: `FileIsIndexable::language_of` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs. This
    keeps the behaviour of `FileIsIndexable::language_of` explicit for every caller in the indexer
    module.

    Business Rules Applied:
    - `FileIsIndexable::language_of` keeps the indexer module rules in one place so every caller
      applies them the same way
    - `FileIsIndexable::language_of` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps:
    - Check `size > MAX_SOURCE_FILE_BYTES` and take the early branch when it holds.
    - `FileIsIndexable::language_of` applies the same rule on every call, independent of call order

    Side Effects:
    - `FileIsIndexable::language_of` performs no I/O and changes no shared state

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `size` - the size of type `u64`, taken by value

    Returns: `Option<Language>`, which is `None` when there is nothing to return.

    Error Handling: `FileIsIndexable::language_of` has no failure path that returns an error; inputs
    that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
    `FileIsIndexable::language_of` explicit for every caller in the indexer module.

    Performance: `FileIsIndexable::language_of` runs in constant time apart from the allocation of
    the value it returns. No background threads or caches are created by this item.

    Business Impact: `FileIsIndexable::language_of` keeps the indexer module rules in one place so
    every caller applies them the same way. `FileIsIndexable::language_of` stays deterministic for
    the same inputs so repeated agent requests give the same answer.

    Generics: No generic type parameters are declared; every type in the signature of
    `FileIsIndexable::language_of` is concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
    `FileIsIndexable::language_of` to its receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn language_of(path: &str, size: u64) -> Option<Language> {
        if size > MAX_SOURCE_FILE_BYTES {
            return None;
        }
        Language::from_path(path)
    }
}
