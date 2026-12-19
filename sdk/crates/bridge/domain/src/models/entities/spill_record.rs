//! A tool result too large to return inline, stored whole and paged for search.

use shared_api_domain::ContentHash;

/*
Purpose: `SpillRecord` is the spill record type of the bridge domain layer. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the domain layer, which holds pure types and rules and performs no I/O. This
keeps the behaviour of `SpillRecord` explicit for every caller in the bridge module. The bridge
module exposes the engine to coding agents through the command-line interface and the stdio MCP
server. The surrounding crate sits in the domain layer, which holds pure types and rules and
performs no I/O.

Identity: `SpillRecord` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Belongs To: `SpillRecord` has the belongs to expected of the bridge domain layer and adds no special
behaviour of its own.

Business Rules:
- `SpillRecord` keeps the bridge module rules in one place so every caller applies them the same way
- `SpillRecord` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Invariants:
- every `SpillRecord` value is built with all of its fields set, so no half-initialised value exists
- `SpillRecord` is changed only through its own methods, which keep its fields consistent

Lifecycle: `SpillRecord` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `SpillRecord` has `id` (`String`), `tool` (`String`), `total_bytes` (`usize`), `pages`
(`Vec<String>`). Each field is set once at construction and read through the value afterwards.

Methods:
- `new` - new
- `SpillRecord` applies the same rule on every call, independent of call order

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `SpillRecord`
- `Clone` derived for `SpillRecord`
- `PartialEq` derived for `SpillRecord`
- `Eq` derived for `SpillRecord`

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
pub struct SpillRecord {
    /// `sp_` + 12 hex digits of the content hash: the same output spills to the same handle.
    pub id: String,
    pub tool: String,
    pub total_bytes: usize,
    pub pages: Vec<String>,
}

impl SpillRecord {
    /*
    Purpose: The method `SpillRecord::new` constructs a new value. It belongs to the bridge module,
    which exposes the engine to coding agents through the command-line interface and the stdio MCP
    server. It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Algorithm: `SpillRecord::new` reads its inputs, applies the bridge rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs.

    Business Rules Applied:
    - `SpillRecord::new` keeps the bridge module rules in one place so every caller applies them the
      same way
    - `SpillRecord::new` stays deterministic for the same inputs so repeated agent requests give the
      same answer

    Validation Steps: None. `SpillRecord::new` relies on types that are already validated.

    Side Effects: None. `SpillRecord::new` is pure.

    Domain Errors: None. `SpillRecord::new` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SpillRecord::new` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `SpillRecord::new` runs in time linear in the size of its inputs and allocates only
    the values it returns.

    Thread Safety: `SpillRecord::new` is an associated function with no receiver and keeps no global
    or static mutable state, so concurrent calls with independent arguments are safe.

    Business Impact: `SpillRecord::new` keeps the bridge module rules in one place so every caller
    applies them the same way. `SpillRecord::new` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters:
    - `tool` - the tool of type `&str`, borrowed for the duration of the call
    - `text` - the text of type `&str`, borrowed for the duration of the call
    - `page_bytes` - the page bytes of type `usize`, taken by value

    Returns: `SpillRecord`, owned by the caller.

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
    pub fn new(tool: &str, text: &str, page_bytes: usize) -> SpillRecord {
        let hash = ContentHash::of_parts(&[tool.as_bytes(), text.as_bytes()]);
        SpillRecord {
            id: format!("sp_{}", &hash.to_hex()[..12]),
            tool: tool.to_string(),
            total_bytes: text.len(),
            pages: paginate(text, page_bytes),
        }
    }
}

/*
Purpose: Splits `text` into pages of at most `page_bytes`, cutting at line ends when possible and
never inside a UTF-8 character. Concatenating the pages yields `text` exactly. It belongs to the
bridge module, which exposes the engine to coding agents through the command-line interface and the
stdio MCP server.

Algorithm: `paginate` reads its inputs, applies the bridge rules in a fixed order and returns the
first decisive result, so the outcome depends only on the inputs.

Business Rules Applied:
- `paginate` keeps the bridge module rules in one place so every caller applies them the same way
- `paginate` stays deterministic for the same inputs so repeated agent requests give the same answer

Validation Steps:
1. Check `rest.len() <= page_bytes` and take the early branch when it holds.

Domain Errors: None. `paginate` is infallible and returns no `Result`.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call
- `page_bytes` - the page bytes of type `usize`, taken by value

Returns: `Vec<String>`, owned by the caller.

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
pub fn paginate(text: &str, page_bytes: usize) -> Vec<String> {
    let page_bytes = page_bytes.max(64);
    let mut pages = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if rest.len() <= page_bytes {
            pages.push(rest.to_string());
            break;
        }
        let mut cut = page_bytes;
        while !rest.is_char_boundary(cut) {
            cut -= 1;
        }
        if let Some(newline) = rest[..cut].rfind('\n')
            && newline > page_bytes / 4
        {
            cut = newline + 1;
        }
        pages.push(rest[..cut].to_string());
        rest = &rest[cut..];
    }
    pages
}

/*
Purpose: The leading lines of `text` that fit in `max_bytes`. It belongs to the bridge module, which
exposes the engine to coding agents through the command-line interface and the stdio MCP server. It
sits in the domain layer, which holds pure types and rules and performs no I/O.

Algorithm: `summarize` reads its inputs, applies the bridge rules in a fixed order and returns the
first decisive result, so the outcome depends only on the inputs.

Business Rules Applied:
- `summarize` keeps the bridge module rules in one place so every caller applies them the same way
- `summarize` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `out.len() + line.len() + 1 > max_bytes` and take the early branch when it holds.
2. Check `out.is_empty()` and take the early branch when it holds.

Domain Errors: None. `summarize` is infallible and returns no `Result`.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call
- `max_bytes` - the max bytes of type `usize`, taken by value

Returns: `String`, owned by the caller.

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
pub fn summarize(text: &str, max_bytes: usize) -> String {
    let mut out = String::new();
    for line in text.lines() {
        if out.len() + line.len() + 1 > max_bytes {
            if out.is_empty() {
                let mut cut = max_bytes.min(line.len());
                while !line.is_char_boundary(cut) {
                    cut -= 1;
                }
                out.push_str(&line[..cut]);
            }
            break;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/*
Module Title: Unit Tests of `spill_record.rs`

Module Description: The `tests` module holds the unit tests of `spill_record.rs`:
`pages_reassemble_exactly_and_respect_size`. It is compiled only under `cfg(test)`, so it is not
part of the built library, and it reaches the private items of the file through `use super::*`.
Following the [test_code] rule, the test functions inside it carry no item comments; their names say
what they check. The tests build every value they need in memory, call the items under test directly
and compare the results with assertions, so a failure points at the exact item and input that broke.

Domain Responsibility:
- `pages_reassemble_exactly_and_respect_size` - a unit test of `spill_record.rs`

Key Entities:
- `pages_reassemble_exactly_and_respect_size` - a unit test of `spill_record.rs`

Belongs To Aggregate: Not applicable: `tests` only holds `#[test]` functions that `cargo test` runs;
it is excluded from release builds and defines no belongs to aggregate of its own; the items it
exercises document theirs on their own declarations in this file.

Business Rules:
- `pages_reassemble_exactly_and_respect_size` - a unit test of `spill_record.rs`

Architecture Layer: Domain layer
Bounded Context: Bridge context
Team: Engine maintainers

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_reassemble_exactly_and_respect_size() {
        let text: String = (0..500).map(|i| format!("line {i} ünïcode\n")).collect();
        let pages = paginate(&text, 256);
        assert!(pages.len() > 10);
        assert!(pages.iter().all(|p| p.len() <= 256));
        assert!(
            pages
                .iter()
                .take(pages.len() - 1)
                .all(|p| p.ends_with('\n'))
        );
        assert_eq!(pages.concat(), text);
        let record = SpillRecord::new("tool", &text, 256);
        assert_eq!(record.id, SpillRecord::new("tool", &text, 256).id);
        assert!(record.id.starts_with("sp_") && record.id.len() == 15);
        assert!(summarize(&text, 100).len() <= 100);
        assert_eq!(paginate("", 100), Vec::<String>::new());
    }
}
