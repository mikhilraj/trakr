//! Byte-budgeted folding: keep the targets and their direct neighbors verbatim, collapse the
//! largest unrelated function bodies into one-line stubs until the file fits.

use std::collections::HashSet;

use shared_api_domain::identity::FOLD_TAG;
use shared_api_domain::{ByteBudget, ByteSpan, ContentHash, EngineError, ErrorCode, Language};

use crate::models::entities::fold_record::FoldRecord;
use crate::models::value_objects::fold_region::FoldRegion;

/// Longest signature written into a stub.
const MAX_STUB_SIGNATURE: usize = 120;

/*
Purpose: The result of folding one file. It belongs to the folder module, which folds source files
into token-budgeted outlines that an agent can expand back to the exact original text. It sits in
the domain layer, which holds pure types and rules and performs no I/O. This keeps the behaviour of
`FoldOutcome` explicit for every caller in the folder module. The folder module folds source files
into token-budgeted outlines that an agent can expand back to the exact original text. The
surrounding crate sits in the domain layer, which holds pure types and rules and performs no I/O.

Business Rules:
- `FoldOutcome` keeps the folder module rules in one place so every caller applies them the same way
- `FoldOutcome` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Aggregate Boundaries: `FoldOutcome` keeps the aggregate consistent on its own; callers change it
only through its methods. This keeps the behaviour of `FoldOutcome` explicit for every caller in the
folder module. The folder module folds source files into token-budgeted outlines that an agent can
expand back to the exact original text.

Invariants:
- every `FoldOutcome` value is built with all of its fields set, so no half-initialised value exists
- `FoldOutcome` is changed only through its own methods, which keep its fields consistent

Fields: `FoldOutcome` has `path` (`String`), `text` (`String`), `folds` (`Vec<FoldRecord>`), `kept`
(`Vec<String>`), `original_bytes` (`usize`), `folded_bytes` (`usize`), `byte_budget` (`usize`). Each
field is set once at construction and read through the value afterwards.

Methods:
- `saved_bytes` - saved bytes
- `FoldOutcome` applies the same rule on every call, independent of call order

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `FoldOutcome`
- `Clone` derived for `FoldOutcome`
- `PartialEq` derived for `FoldOutcome`
- `Eq` derived for `FoldOutcome`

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
pub struct FoldOutcome {
    pub path: String,
    pub text: String,
    pub folds: Vec<FoldRecord>,
    /// Names of the regions kept verbatim because they are targets or direct neighbors.
    pub kept: Vec<String>,
    pub original_bytes: usize,
    pub folded_bytes: usize,
    pub byte_budget: usize,
}

impl FoldOutcome {
    /*
    Purpose: The method `FoldOutcome::saved_bytes` updates bytes. It belongs to the folder module,
    which folds source files into token-budgeted outlines that an agent can expand back to the exact
    original text. It sits in the domain layer, which holds pure types and rules and performs no
    I/O.

    Business Rules Applied:
    - `FoldOutcome::saved_bytes` keeps the folder module rules in one place so every caller applies
      them the same way
    - `FoldOutcome::saved_bytes` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Validation Steps: None. `FoldOutcome::saved_bytes` relies on types that are already validated.

    Side Effects: None. `FoldOutcome::saved_bytes` is pure.

    Domain Errors: None. `FoldOutcome::saved_bytes` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FoldOutcome::saved_bytes` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `FoldOutcome::saved_bytes` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `FoldOutcome::saved_bytes` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `FoldOutcome::saved_bytes` keeps the folder module rules in one place so every
    caller applies them the same way. `FoldOutcome::saved_bytes` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters: None. `FoldOutcome::saved_bytes` takes no arguments besides the `&self` receiver.

    Returns: `usize`, owned by the caller. The caller owns the returned value and may keep it after
    `FoldOutcome::saved_bytes` ends.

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
    pub fn saved_bytes(&self) -> usize {
        self.original_bytes.saturating_sub(self.folded_bytes)
    }
}

/*
Purpose: Inputs of one fold decision. It belongs to the folder module, which folds source files into
token-budgeted outlines that an agent can expand back to the exact original text. It sits in the
domain layer, which holds pure types and rules and performs no I/O. This keeps the behaviour of
`FoldPlan` explicit for every caller in the folder module. The folder module folds source files into
token-budgeted outlines that an agent can expand back to the exact original text. The surrounding
crate sits in the domain layer, which holds pure types and rules and performs no I/O.

Business Rules:
- `FoldPlan` keeps the folder module rules in one place so every caller applies them the same way
- `FoldPlan` stays deterministic for the same inputs so repeated agent requests give the same answer

Aggregate Boundaries: `FoldPlan` keeps the aggregate consistent on its own; callers change it only
through its methods. This keeps the behaviour of `FoldPlan` explicit for every caller in the folder
module. The folder module folds source files into token-budgeted outlines that an agent can expand
back to the exact original text.

Invariants:
- every `FoldPlan` value is built with all of its fields set, so no half-initialised value exists
- `FoldPlan` is changed only through its own methods, which keep its fields consistent

Fields: `FoldPlan` has `path` (`&'a str`), `language` (`Language`), `source` (`&'a str`), `regions`
(`&'a [FoldRegion]`), `targets` (`&'a [String]`), `budget` (`ByteBudget`). Each field is set once at
construction and read through the value afterwards.

Methods:
- `execute` - execute
- `record` - record
- `FoldPlan` applies the same rule on every call, independent of call order

Generics: None. No generic parameters.
Lifetimes: `'a` ties the borrowed data to its owner so no reference outlives the value it points
into.

Implements:
- `FoldPlan` - the only item this section concerns

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub struct FoldPlan<'a> {
    pub path: &'a str,
    pub language: Language,
    pub source: &'a str,
    pub regions: &'a [FoldRegion],
    pub targets: &'a [String],
    pub budget: ByteBudget,
}

impl FoldPlan<'_> {
    /*
    Purpose: The method `FoldPlan::execute` runs the operation. It belongs to the folder module,
    which folds source files into token-budgeted outlines that an agent can expand back to the exact
    original text. It sits in the domain layer, which holds pure types and rules and performs no
    I/O.

    Business Rules Applied:
    - `FoldPlan::execute` keeps the folder module rules in one place so every caller applies them
      the same way
    - `FoldPlan::execute` stays deterministic for the same inputs so repeated agent requests give
      the same answer

    Validation Steps:
    1. Check `matches.is_empty()` and take the early branch when it holds.
    2. Check `is_target_or_inside || wraps_target || callee || caller` and take the early branch
      when it holds.
    3. Check `size > max` and take the early branch when it holds.
    4. Check `size <= max` and take the early branch when it holds.

    Side Effects: None. `FoldPlan::execute` is pure.

    Domain Errors:
    - `EngineError` with code `SymbolNotFound`, returned when the symbol not found case occurs
    - `EngineError` with code `ByteBudgetTooSmall`, returned when the byte budget too small case
      occurs

    Pre/Post Conditions: Before the call the inputs of `FoldPlan::execute` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `FoldPlan::execute` runs in time linear in the size of its input collections and
    allocates only the values it returns.

    Thread Safety: `FoldPlan::execute` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `FoldPlan::execute` keeps the folder module rules in one place so every caller
    applies them the same way. `FoldPlan::execute` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters: None. `FoldPlan::execute` takes no arguments besides the `&self` receiver.

    Returns: `Result<FoldOutcome, EngineError>`, carrying `FoldOutcome` on success or `EngineError`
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
    pub fn execute(&self) -> Result<FoldOutcome, EngineError> {
        let file_hash = ContentHash::of(self.source.as_bytes());
        let regions = self.regions;

        // Foldable candidates: outermost callables (a nested closure folds with its parent).
        let callables: Vec<usize> = (0..regions.len())
            .filter(|&i| regions[i].kind.is_callable())
            .collect();
        let candidates: Vec<usize> = callables
            .iter()
            .copied()
            .filter(|&i| {
                !callables.iter().any(|&j| {
                    j != i
                        && regions[j].span.contains(regions[i].span)
                        && regions[j].span != regions[i].span
                })
            })
            .collect();

        // Targets, then their direct neighbors (callees and callers within the file).
        let mut target_regions: Vec<usize> = Vec::new();
        for target in self.targets {
            let matches: Vec<usize> = (0..regions.len())
                .filter(|&i| {
                    let r = &regions[i];
                    r.name == *target
                        || r.container.as_ref().is_some_and(|c| {
                            format!("{c}.{}", r.name) == *target
                                || format!("{c}::{}", r.name) == *target
                        })
                })
                .collect();
            if matches.is_empty() {
                return Err(EngineError::new(
                    ErrorCode::SymbolNotFound,
                    format!("no definition named `{target}` in {}", self.path),
                ));
            }
            target_regions.extend(matches);
        }
        let target_names: HashSet<&str> = target_regions
            .iter()
            .map(|&i| regions[i].name.as_str())
            .collect();
        let target_calls: HashSet<&str> = target_regions
            .iter()
            .flat_map(|&i| regions[i].calls.iter().map(String::as_str))
            .collect();
        let mut keep: HashSet<usize> = HashSet::new();
        for &c in &candidates {
            let region = &regions[c];
            let is_target_or_inside = target_regions
                .iter()
                .any(|&t| regions[t].span.contains(region.span));
            let wraps_target = target_regions
                .iter()
                .any(|&t| region.span.contains(regions[t].span));
            let callee = target_calls.contains(region.name.as_str());
            let caller = region
                .calls
                .iter()
                .any(|n| target_names.contains(n.as_str()));
            if is_target_or_inside || wraps_target || callee || caller {
                keep.insert(c);
            }
        }

        let original_bytes = self.source.len();
        let max = self.budget.max_bytes();
        let mut kept: Vec<String> = keep.iter().map(|&i| regions[i].name.clone()).collect();
        kept.sort();
        kept.dedup();

        let mut size = original_bytes;
        let mut chosen: Vec<FoldRecord> = Vec::new();
        if size > max {
            let mut foldable: Vec<(usize, FoldRecord)> = candidates
                .iter()
                .copied()
                .filter(|c| !keep.contains(c))
                .filter_map(|c| self.record(&regions[c], file_hash).map(|r| (c, r)))
                .filter(|(_, r)| r.stub.len() < r.original.len())
                .collect();
            foldable.sort_by(|a, b| {
                let saved = |r: &FoldRecord| r.original.len() - r.stub.len();
                saved(&b.1).cmp(&saved(&a.1)).then(a.0.cmp(&b.0))
            });
            for (_, record) in foldable {
                if size <= max {
                    break;
                }
                size -= record.original.len() - record.stub.len();
                chosen.push(record);
            }
            if size > max {
                return Err(EngineError::new(
                    ErrorCode::ByteBudgetTooSmall,
                    format!(
                        "{} folds to at least {size} bytes with its targets kept, above the {max}-byte budget",
                        self.path
                    ),
                ));
            }
        }
        chosen.sort_by_key(|r| r.span.start);
        let text = splice(self.source, &chosen);
        Ok(FoldOutcome {
            path: self.path.to_string(),
            folded_bytes: text.len(),
            text,
            folds: chosen,
            kept,
            original_bytes,
            byte_budget: max,
        })
    }

    /*
    Purpose: The method `FoldPlan::record` computes the record result from its arguments. It belongs
    to the folder module, which folds source files into token-budgeted outlines that an agent can
    expand back to the exact original text. It sits in the domain layer, which holds pure types and
    rules and performs no I/O.

    Business Rules Applied:
    - `FoldPlan::record` keeps the folder module rules in one place so every caller applies them the
      same way
    - `FoldPlan::record` stays deterministic for the same inputs so repeated agent requests give the
      same answer

    Validation Steps: None. `FoldPlan::record` relies on types that are already validated.

    Side Effects: None. `FoldPlan::record` is pure.

    Domain Errors: None. `FoldPlan::record` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `FoldPlan::record` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `FoldPlan::record` runs in constant time apart from the allocation of the value it
    returns.

    Thread Safety: `FoldPlan::record` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `FoldPlan::record` keeps the folder module rules in one place so every caller
    applies them the same way. `FoldPlan::record` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters:
    - `region` - the region of type `&FoldRegion`, borrowed for the duration of the call
    - `file_hash` - the file hash of type `ContentHash`, taken by value

    Returns: `Option<FoldRecord>`, which is `None` when there is nothing to return.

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
    fn record(&self, region: &FoldRegion, file_hash: ContentHash) -> Option<FoldRecord> {
        let original = self
            .source
            .get(region.span.start..region.span.end)?
            .to_string();
        let id = fold_id(self.path, file_hash, region.span);
        let lines = region.end_line - region.start_line + 1;
        let signature = one_line(&region.signature);
        let stub = format!(
            "{} [{FOLD_TAG} {id} · {lines} lines · {signature}]",
            self.language.line_comment()
        );
        Some(FoldRecord {
            id,
            path: self.path.to_string(),
            file_hash,
            span: region.span,
            start_line: region.start_line,
            end_line: region.end_line,
            name: region.name.clone(),
            signature,
            original,
            stub,
        })
    }
}

/*
Purpose: A stable 12-hex-digit handle for a region of a file version. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O.

Business Rules Applied:
- `fold_id` keeps the folder module rules in one place so every caller applies them the same way
- `fold_id` stays deterministic for the same inputs so repeated agent requests give the same answer

Validation Steps: None. `fold_id` relies on types that are already validated.

Domain Errors: None. `fold_id` is infallible and returns no `Result`.

Parameters:
- `path` - the path of type `&str`, borrowed for the duration of the call
- `file_hash` - the file hash of type `ContentHash`, taken by value
- `span` - the span of type `ByteSpan`, taken by value

Returns: `String`, owned by the caller. The caller owns the returned value and may keep it after
`fold_id` ends.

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
pub fn fold_id(path: &str, file_hash: ContentHash, span: ByteSpan) -> String {
    let hash = ContentHash::of_parts(&[
        path.as_bytes(),
        file_hash.to_hex().as_bytes(),
        &(span.start as u64).to_le_bytes(),
        &(span.end as u64).to_le_bytes(),
    ]);
    hash.to_hex()[..12].to_string()
}

/*
Purpose: The function `one_line` computes the one line result from its arguments. It belongs to the
folder module, which folds source files into token-budgeted outlines that an agent can expand back
to the exact original text. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Business Rules Applied:
- `one_line` keeps the folder module rules in one place so every caller applies them the same way
- `one_line` stays deterministic for the same inputs so repeated agent requests give the same answer

Validation Steps:
1. Check `line.len() > MAX_STUB_SIGNATURE` and take the early branch when it holds.

Domain Errors: None. `one_line` is infallible and returns no `Result`.

Parameters:
- `signature` - the signature of type `&str`, borrowed for the duration of the call

Returns: `String`, owned by the caller. The caller owns the returned value and may keep it after
`one_line` ends.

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
fn one_line(signature: &str) -> String {
    let mut line = signature.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.len() > MAX_STUB_SIGNATURE {
        let mut cut = MAX_STUB_SIGNATURE;
        while !line.is_char_boundary(cut) {
            cut -= 1;
        }
        line.truncate(cut);
        line.push('…');
    }
    line
}

/*
Purpose: Replaces each record's span with its stub. Records must not overlap. It belongs to the
folder module, which folds source files into token-budgeted outlines that an agent can expand back
to the exact original text. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Business Rules Applied:
- `splice` keeps the folder module rules in one place so every caller applies them the same way
- `splice` stays deterministic for the same inputs so repeated agent requests give the same answer

Validation Steps: None. `splice` relies on types that are already validated.

Domain Errors: None. `splice` is infallible and returns no `Result`.

Parameters:
- `source` - the source of type `&str`, borrowed for the duration of the call
- `records` - the records of type `&[FoldRecord]`, borrowed for the duration of the call

Returns: `String`, owned by the caller. The caller owns the returned value and may keep it after
`splice` ends.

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
fn splice(source: &str, records: &[FoldRecord]) -> String {
    let mut out = String::with_capacity(source.len());
    let mut cursor = 0;
    for record in records {
        out.push_str(&source[cursor..record.span.start]);
        out.push_str(&record.stub);
        cursor = record.span.end;
    }
    out.push_str(&source[cursor..]);
    out
}

/*
Purpose: Restores the original bytes of every record's stub found in `text`. It belongs to the
folder module, which folds source files into token-budgeted outlines that an agent can expand back
to the exact original text. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Business Rules Applied:
- `unsplice` keeps the folder module rules in one place so every caller applies them the same way
- `unsplice` stays deterministic for the same inputs so repeated agent requests give the same answer

Validation Steps: None. `unsplice` relies on types that are already validated.

Domain Errors:
- `EngineError` when the input or the underlying resource cannot satisfy the request

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call
- `records` - the records of type `&[FoldRecord]`, borrowed for the duration of the call

Returns: `Result<String, EngineError>`, carrying `String` on success or `EngineError` when the
operation is refused.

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
pub fn unsplice(text: &str, records: &[FoldRecord]) -> Result<String, EngineError> {
    let mut out = text.to_string();
    for record in records {
        let Some(at) = out.find(&record.stub) else {
            return Err(EngineError::validation(format!(
                "the stub of fold {} is not present in the given text",
                record.id
            )));
        };
        out.replace_range(at..at + record.stub.len(), &record.original);
    }
    Ok(out)
}

/*
Purpose: Fold ids referenced by stubs in `text`, in order of appearance. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O.

Business Rules Applied:
- `find_stub_ids` keeps the folder module rules in one place so every caller applies them the same
  way
- `find_stub_ids` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `!id.is_empty() && !ids.contains(&id)` and take the early branch when it holds.

Domain Errors: None. `find_stub_ids` is infallible and returns no `Result`.

Parameters:
- `text` - the text of type `&str`, borrowed for the duration of the call

Returns: `Vec<String>`, owned by the caller. The caller owns the returned value and may keep it
after `find_stub_ids` ends.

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
pub fn find_stub_ids(text: &str) -> Vec<String> {
    let marker = format!("[{FOLD_TAG} ");
    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(&marker) {
        rest = &rest[at + marker.len()..];
        let id: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        if !id.is_empty() && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/*
Module Title: Folder Domain Tests

Module Description: The `tests` module holds `SRC`, `region`. It belongs to the folder module, which
folds source files into token-budgeted outlines that an agent can expand back to the exact original
text. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Domain Responsibility:
- `tests` gathers the tests items of the folder domain crate under one path
- `tests` keeps each tests item in its own file so every item has one home

Key Aggregates:
- `SRC` - the src item
- `region` - the region item

Business Rules:
- items under `tests` depend only on the layers below the domain layer
- each file under `tests` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Folder context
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
    use shared_api_domain::SymbolKind;

    const SRC: &str = "fn alpha() {\n    beta();\n}\n\nfn beta() {\n    1 + 1;\n}\n\nfn gamma() {\n    let first_value = 1;\n    let second_value = 2;\n    let third_value = 3;\n    let fourth_value = 4;\n    first_value + second_value + third_value + fourth_value;\n}\n\nfn delta() {\n    let long_name = 42;\n    let another = long_name * 2;\n    let yet_another = another * 3;\n    yet_another;\n}\n\nfn epsilon() {\n    let a = 1;\n    let b = a + 1;\n    let c = b + 1;\n    c;\n}\n";

    /*
    Purpose: Test `region` checks that region. It belongs to the folder module, which folds source
    files into token-budgeted outlines that an agent can expand back to the exact original text. It
    sits in the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `region` keeps the folder module rules in one place so every caller applies them the same way
    - `region` stays deterministic for the same inputs so repeated agent requests give the same
      answer

    Validation Steps: None. `region` relies on types that are already validated.

    Domain Errors: None. `region` is infallible and returns no `Result`.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call
    - `calls` - the calls of type `&[&str]`, borrowed for the duration of the call

    Returns: `FoldRegion`, owned by the caller. The caller owns the returned value and may keep it
    after `region` ends.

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
    fn region(name: &str, calls: &[&str]) -> FoldRegion {
        let start = SRC.find(&format!("fn {name}")).unwrap();
        let end = start + SRC[start..].find("\n}").unwrap() + 2;
        let start_line = SRC[..start].lines().count() as u32 + 1;
        let end_line = start_line + SRC[start..end].lines().count() as u32 - 1;
        FoldRegion {
            name: name.into(),
            kind: SymbolKind::Function,
            signature: format!("fn {name}()"),
            span: ByteSpan::new(start, end),
            start_line,
            end_line,
            calls: calls.iter().map(|c| c.to_string()).collect(),
            container: None,
        }
    }

    /*
    Purpose: Test `regions` checks that regions. It belongs to the folder module, which folds source
    files into token-budgeted outlines that an agent can expand back to the exact original text. It
    sits in the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `regions` keeps the folder module rules in one place so every caller applies them the same way
    - `regions` stays deterministic for the same inputs so repeated agent requests give the same
      answer

    Validation Steps: None. `regions` relies on types that are already validated.

    Domain Errors: None. `regions` is infallible and returns no `Result`.

    Parameters: None. `regions` takes no arguments.

    Returns: `Vec<FoldRegion>`, owned by the caller. The caller owns the returned value and may keep
    it after `regions` ends.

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
    fn regions() -> Vec<FoldRegion> {
        vec![
            region("alpha", &["beta"]),
            region("beta", &[]),
            region("gamma", &[]),
            region("delta", &[]),
            region("epsilon", &[]),
        ]
    }

    /*
    Purpose: Test `plan` checks that plan. It belongs to the folder module, which folds source files
    into token-budgeted outlines that an agent can expand back to the exact original text. It sits
    in the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `plan` keeps the folder module rules in one place so every caller applies them the same way
    - `plan` stays deterministic for the same inputs so repeated agent requests give the same answer

    Validation Steps: None. `plan` relies on types that are already validated.

    Domain Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Parameters:
    - `targets` - the targets of type `&[&str]`, borrowed for the duration of the call
    - `budget` - the budget of type `usize`, taken by value

    Returns: `Result<FoldOutcome, EngineError>`, carrying `FoldOutcome` on success or `EngineError`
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
    fn plan(targets: &[&str], budget: usize) -> Result<FoldOutcome, EngineError> {
        let regions = regions();
        let targets: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
        FoldPlan {
            path: "src/lib.rs",
            language: Language::Rust,
            source: SRC,
            regions: &regions,
            targets: &targets,
            budget: ByteBudget::new(budget).unwrap(),
        }
        .execute()
    }

    /*
    Purpose: Test `keeps_targets_and_neighbors_and_folds_the_rest` checks that keeps targets and
    neighbors and folds the rest. It belongs to the folder module, which folds source files into
    token-budgeted outlines that an agent can expand back to the exact original text. It sits in the
    domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `keeps_targets_and_neighbors_and_folds_the_rest` keeps the folder module rules in one place so
      every caller applies them the same way
    - `keeps_targets_and_neighbors_and_folds_the_rest` stays deterministic for the same inputs so
      repeated agent requests give the same answer

    Validation Steps: None. `keeps_targets_and_neighbors_and_folds_the_rest` relies on types that
    are already validated.

    Domain Errors: None. `keeps_targets_and_neighbors_and_folds_the_rest` is infallible and returns
    no `Result`.

    Parameters: None. `keeps_targets_and_neighbors_and_folds_the_rest` takes no arguments.

    Returns: None. `keeps_targets_and_neighbors_and_folds_the_rest` returns unit and reports its
    outcome through its side effects.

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
    fn keeps_targets_and_neighbors_and_folds_the_rest() {
        let outcome = plan(&["beta"], 300).unwrap();
        assert_eq!(outcome.kept, vec!["alpha".to_string(), "beta".to_string()]);
        assert!(outcome.text.contains("fn alpha() {\n    beta();\n}"));
        assert!(outcome.text.contains("fn beta() {"));
        for fold in &outcome.folds {
            assert!(["gamma", "delta", "epsilon"].contains(&fold.name.as_str()));
            assert!(outcome.text.contains(&fold.stub));
            assert!(
                fold.stub
                    .starts_with(&format!("// [{FOLD_TAG} {} · ", fold.id))
            );
        }
        assert!(outcome.folded_bytes <= outcome.byte_budget);
        assert_eq!(unsplice(&outcome.text, &outcome.folds).unwrap(), SRC);
    }

    /*
    Purpose: Test `fits_without_folding_when_under_budget` checks that fits without folding when
    under budget. It belongs to the folder module, which folds source files into token-budgeted
    outlines that an agent can expand back to the exact original text. It sits in the domain layer,
    which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `fits_without_folding_when_under_budget` keeps the folder module rules in one place so every
      caller applies them the same way
    - `fits_without_folding_when_under_budget` stays deterministic for the same inputs so repeated
      agent requests give the same answer

    Validation Steps: None. `fits_without_folding_when_under_budget` relies on types that are
    already validated.

    Domain Errors: None. `fits_without_folding_when_under_budget` is infallible and returns no
    `Result`.

    Parameters: None. `fits_without_folding_when_under_budget` takes no arguments.

    Returns: None. `fits_without_folding_when_under_budget` returns unit and reports its outcome
    through its side effects.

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
    fn fits_without_folding_when_under_budget() {
        let outcome = plan(&[], 4096).unwrap();
        assert!(outcome.folds.is_empty());
        assert_eq!(outcome.text, SRC);
    }

    /*
    Purpose: Test `folds_largest_first_and_round_trips` checks that folds largest first and round
    trips. It belongs to the folder module, which folds source files into token-budgeted outlines
    that an agent can expand back to the exact original text. It sits in the domain layer, which
    holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `folds_largest_first_and_round_trips` keeps the folder module rules in one place so every
      caller applies them the same way
    - `folds_largest_first_and_round_trips` stays deterministic for the same inputs so repeated
      agent requests give the same answer

    Validation Steps: None. `folds_largest_first_and_round_trips` relies on types that are already
    validated.

    Domain Errors: None. `folds_largest_first_and_round_trips` is infallible and returns no
    `Result`.

    Parameters: None. `folds_largest_first_and_round_trips` takes no arguments.

    Returns: None. `folds_largest_first_and_round_trips` returns unit and reports its outcome
    through its side effects.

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
    fn folds_largest_first_and_round_trips() {
        let outcome = plan(&[], SRC.len() - 40).unwrap();
        assert_eq!(outcome.folds.len(), 1);
        assert_eq!(outcome.folds[0].name, "gamma");
        assert_eq!(
            find_stub_ids(&outcome.text),
            vec![outcome.folds[0].id.clone()]
        );
        assert_eq!(unsplice(&outcome.text, &outcome.folds).unwrap(), SRC);
    }

    /*
    Purpose: Test `reports_unknown_targets_and_impossible_budgets` checks that reports unknown
    targets and impossible budgets. It belongs to the folder module, which folds source files into
    token-budgeted outlines that an agent can expand back to the exact original text. It sits in the
    domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `reports_unknown_targets_and_impossible_budgets` keeps the folder module rules in one place so
      every caller applies them the same way
    - `reports_unknown_targets_and_impossible_budgets` stays deterministic for the same inputs so
      repeated agent requests give the same answer

    Validation Steps: None. `reports_unknown_targets_and_impossible_budgets` relies on types that
    are already validated.

    Domain Errors: None. `reports_unknown_targets_and_impossible_budgets` is infallible and returns
    no `Result`.

    Parameters: None. `reports_unknown_targets_and_impossible_budgets` takes no arguments.

    Returns: None. `reports_unknown_targets_and_impossible_budgets` returns unit and reports its
    outcome through its side effects.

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
    fn reports_unknown_targets_and_impossible_budgets() {
        assert_eq!(
            plan(&["nope"], 4096).unwrap_err().code,
            ErrorCode::SymbolNotFound
        );
        let err = plan(&["alpha", "gamma", "delta", "epsilon"], 256).unwrap_err();
        assert_eq!(err.code, ErrorCode::ByteBudgetTooSmall);
    }

    /*
    Purpose: Test `fold_ids_are_content_addressed` checks that fold ids are content addressed. It
    belongs to the folder module, which folds source files into token-budgeted outlines that an
    agent can expand back to the exact original text. It sits in the domain layer, which holds pure
    types and rules and performs no I/O.

    Business Rules Applied:
    - `fold_ids_are_content_addressed` keeps the folder module rules in one place so every caller
      applies them the same way
    - `fold_ids_are_content_addressed` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps: None. `fold_ids_are_content_addressed` relies on types that are already
    validated.

    Domain Errors: None. `fold_ids_are_content_addressed` is infallible and returns no `Result`.

    Parameters: None. `fold_ids_are_content_addressed` takes no arguments.

    Returns: None. `fold_ids_are_content_addressed` returns unit and reports its outcome through its
    side effects.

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
    fn fold_ids_are_content_addressed() {
        let span = ByteSpan::new(1, 9);
        let a = fold_id("a.rs", ContentHash::of(b"x"), span);
        assert_eq!(a, fold_id("a.rs", ContentHash::of(b"x"), span));
        assert_ne!(a, fold_id("a.rs", ContentHash::of(b"y"), span));
        assert_eq!(a.len(), 12);
    }
}
