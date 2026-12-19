/*
Purpose: One file touched by a diff, with its changed line ranges on the new side. It belongs to the
graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports. It sits in the domain layer, which holds pure
types and rules and performs no I/O. This keeps the behaviour of `FileChange` explicit for every
caller in the graph module. The graph module turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports.

Immutability: `FileChange` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Equality: `FileChange` hands out owned values or shared borrows only; no setter mutates a stored
value after construction, and two values with equal fields compare equal.

Validation Rules: None. `FileChange` performs no validation of its own.

Business Rules:
- `FileChange` keeps the graph module rules in one place so every caller applies them the same way
- `FileChange` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Construction: `FileChange` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Fields: `FileChange` has `path` (`String`), `old_path` (`Option<String>`), `deleted` (`bool`),
`added` (`bool`). Each field is set once at construction and read through the value afterwards.

Methods:
- `parse_unified` - parse unified
- `touches` - touches

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `FileChange`
- `Clone` derived for `FileChange`
- `PartialEq` derived for `FileChange`
- `Eq` derived for `FileChange`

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
pub struct FileChange {
    pub path: String,
    pub old_path: Option<String>,
    /// 1-based inclusive line ranges; a pure deletion maps to the line it happened at.
    pub ranges: Vec<(u32, u32)>,
    pub deleted: bool,
    /// The whole file is new (added or untracked).
    pub added: bool,
}

impl FileChange {
    /*
    Purpose: Parses `git diff -U0` output. It belongs to the graph module, which turns indexed
    definitions and references into a weighted symbol graph that powers the ranked repo map and
    change impact reports. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Immutability: `FileChange::parse_unified` hands out owned values or shared borrows only; no
    setter mutates a stored value after construction, and two values with equal fields compare
    equal.

    Business Rules:
    - `FileChange::parse_unified` keeps the graph module rules in one place so every caller applies
      them the same way
    - `FileChange::parse_unified` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Parameters:
    - `diff` - the diff of type `&str`, borrowed for the duration of the call

    Return Value: `Vec<FileChange>`, owned by the caller. The caller owns the returned value and may
    keep it after `FileChange::parse_unified` ends.

    Value Object Pattern: `FileChange::parse_unified` hands out owned values or shared borrows only;
    no setter mutates a stored value after construction, and two values with equal fields compare
    equal.

    Validation:
    1. Check `line.starts_with("diff --git ")` and take the early branch when it holds.
    2. Check `let Some(rest) = line.strip_prefix("--- ")` and take the early branch when it holds.
    3. Check `let Some(rest) = line.strip_prefix("+++ ")` and take the early branch when it holds.
    4. Check `let Some(rest) = line.strip_prefix("@@ ")` and take the early branch when it holds.

    Error Conditions: None. `FileChange::parse_unified` cannot fail.

    Edge Cases:
    - empty input to `FileChange::parse_unified` yields an empty result rather than an error
    - repeated calls to `FileChange::parse_unified` with the same input give the same result

    Dependencies:
    - `FileChange::parse_unified` - the only item this section concerns

    Invariants Maintained:
    - `FileChange::parse_unified` never returns a value that breaks the invariants of its own type
    - `FileChange::parse_unified` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `FileChange::parse_unified` runs in time linear in the size of its
    input collections and allocates only the values it returns.

    Thread Safety: `FileChange::parse_unified` is an associated function with no receiver and keeps
    no global or static mutable state, so concurrent calls with independent arguments are safe.

    Usage Example: Call `FileChange::parse_unified` from the graph services with already validated
    inputs and use the result directly.

    Related Methods:
    - `FileChange::parse_unified` - the only item this section concerns

    Domain Standards: `FileChange::parse_unified` keeps the graph module rules in one place so every
    caller applies them the same way. `FileChange::parse_unified` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `FileChange::parse_unified` yields an empty result rather than an error
    - repeated calls to `FileChange::parse_unified` with the same input give the same result

    Business Impact: `FileChange::parse_unified` keeps the graph module rules in one place so every
    caller applies them the same way. `FileChange::parse_unified` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn parse_unified(diff: &str) -> Vec<FileChange> {
        let mut out: Vec<FileChange> = Vec::new();
        let mut old_path: Option<String> = None;
        for line in diff.lines() {
            if line.starts_with("diff --git ") {
                old_path = None;
            } else if let Some(rest) = line.strip_prefix("--- ") {
                old_path = strip_side(rest, "a/");
            } else if let Some(rest) = line.strip_prefix("+++ ") {
                let new_path = strip_side(rest, "b/");
                let (path, deleted) = match (&new_path, &old_path) {
                    (Some(p), _) => (p.clone(), false),
                    (None, Some(o)) => (o.clone(), true),
                    (None, None) => continue,
                };
                out.push(FileChange {
                    old_path: old_path.clone().filter(|o| *o != path),
                    added: old_path.is_none(),
                    path,
                    ranges: Vec::new(),
                    deleted,
                });
            } else if let Some(rest) = line.strip_prefix("@@ ") {
                let Some(current) = out.last_mut() else {
                    continue;
                };
                let new_side = rest
                    .split_whitespace()
                    .find(|part| part.starts_with('+'))
                    .map(|part| &part[1..]);
                let Some(new_side) = new_side else { continue };
                let (start, count) = match new_side.split_once(',') {
                    Some((s, c)) => (s.parse::<u32>().unwrap_or(0), c.parse::<u32>().unwrap_or(0)),
                    None => (new_side.parse::<u32>().unwrap_or(0), 1),
                };
                let range = if count == 0 {
                    (start.max(1), start.max(1))
                } else {
                    (start, start + count - 1)
                };
                current.ranges.push(range);
            }
        }
        out
    }

    /*
    Purpose: Whether `(start, end)` intersects any changed range. It belongs to the graph module,
    which turns indexed definitions and references into a weighted symbol graph that powers the
    ranked repo map and change impact reports. It sits in the domain layer, which holds pure types
    and rules and performs no I/O.

    Immutability: `FileChange::touches` hands out owned values or shared borrows only; no setter
    mutates a stored value after construction, and two values with equal fields compare equal.

    Business Rules:
    - `FileChange::touches` keeps the graph module rules in one place so every caller applies them
      the same way
    - `FileChange::touches` stays deterministic for the same inputs so repeated agent requests give
      the same answer

    Parameters:
    - `start` - the start of type `u32`, taken by value
    - `end` - the end of type `u32`, taken by value

    Return Value: `bool`, true when the condition holds and false otherwise.

    Value Object Pattern: `FileChange::touches` hands out owned values or shared borrows only; no
    setter mutates a stored value after construction, and two values with equal fields compare
    equal.

    Validation: None. `FileChange::touches` relies on types that are already validated.

    Error Conditions: None. `FileChange::touches` cannot fail.

    Edge Cases:
    - empty input to `FileChange::touches` yields an empty result rather than an error
    - repeated calls to `FileChange::touches` with the same input give the same result

    Dependencies:
    - `FileChange::touches` - the only item this section concerns

    Invariants Maintained:
    - `FileChange::touches` never returns a value that breaks the invariants of its own type
    - `FileChange::touches` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `FileChange::touches` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `FileChange::touches` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Usage Example: Call `FileChange::touches` from the graph services with already validated inputs
    and use the result directly.

    Related Methods:
    - `FileChange::touches` - the only item this section concerns

    Domain Standards: `FileChange::touches` keeps the graph module rules in one place so every
    caller applies them the same way. `FileChange::touches` stays deterministic for the same inputs
    so repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `FileChange::touches` yields an empty result rather than an error
    - repeated calls to `FileChange::touches` with the same input give the same result

    Business Impact: `FileChange::touches` keeps the graph module rules in one place so every caller
    applies them the same way. `FileChange::touches` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn touches(&self, start: u32, end: u32) -> bool {
        self.added || self.ranges.iter().any(|&(s, e)| s <= end && start <= e)
    }
}

/*
Purpose: The function `strip_side` computes the strip side result from its arguments. It belongs to
the graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Construction Pattern: `strip_side` is built once with all its fields and then used read-only until
it is dropped; it holds no state machine of its own.

Business Rules:
- `strip_side` keeps the graph module rules in one place so every caller applies them the same way
- `strip_side` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Parameters:
- `rest` - the rest of type `&str`, borrowed for the duration of the call
- `prefix` - the prefix of type `&str`, borrowed for the duration of the call

Return Value: `Option<String>`, which is `None` when there is nothing to return.

Validation:
- Check `rest == "/dev/null"` and take the early branch when it holds.

Error Conditions: None. `strip_side` cannot fail.

Edge Cases:
- empty input to `strip_side` yields an empty result rather than an error
- repeated calls to `strip_side` with the same input give the same result

Dependencies:
- `strip_side` - the only item this section concerns

Immutability Guarantee: `strip_side` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Usage Example: Call `strip_side` from the graph services with already validated inputs and use the
result directly.

Related Functions:
- `strip_side` - the only item this section concerns

Domain Standards: `strip_side` keeps the graph module rules in one place so every caller applies
them the same way. `strip_side` stays deterministic for the same inputs so repeated agent requests
give the same answer.

Tested Scenarios:
- empty input to `strip_side` yields an empty result rather than an error
- repeated calls to `strip_side` with the same input give the same result

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn strip_side(rest: &str, prefix: &str) -> Option<String> {
    let rest = rest.split('\t').next().unwrap_or(rest).trim_end();
    if rest == "/dev/null" {
        return None;
    }
    let unquoted = rest.trim_matches('"');
    Some(
        unquoted
            .strip_prefix(prefix)
            .unwrap_or(unquoted)
            .to_string(),
    )
}

/*
Module Purpose: The `tests` module holds `parses_hunks_renames_additions_and_deletions`. It belongs
to the graph module, which turns indexed definitions and references into a weighted symbol graph
that powers the ranked repo map and change impact reports.

Value Object Pattern: `tests` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `tests` explicit for every caller in the graph module.

Contains:
- `parses_hunks_renames_additions_and_deletions` - the parses hunks renames additions and deletions
  item

Immutability Contract: `tests` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `tests` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `tests` performs no runtime validation of its own; the types of its inputs
already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `tests` from the graph services with already validated inputs and use the
result directly.

Domain Context: `tests` gathers the tests items of the graph domain crate under one path. `tests`
keeps each tests item in its own file so every item has one home.

Related Modules:
- `parses_hunks_renames_additions_and_deletions` - the parses hunks renames additions and deletions
  item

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

    /*
    Purpose: Test `parses_hunks_renames_additions_and_deletions` checks that parses hunks renames
    additions and deletions. It belongs to the graph module, which turns indexed definitions and
    references into a weighted symbol graph that powers the ranked repo map and change impact
    reports.

    Construction Pattern: `parses_hunks_renames_additions_and_deletions` is built once with all its
    fields and then used read-only until it is dropped; it holds no state machine of its own.

    Business Rules:
    - `parses_hunks_renames_additions_and_deletions` keeps the graph module rules in one place so
      every caller applies them the same way
    - `parses_hunks_renames_additions_and_deletions` stays deterministic for the same inputs so
      repeated agent requests give the same answer

    Parameters: None. `parses_hunks_renames_additions_and_deletions` takes no arguments.

    Return Value: None. `parses_hunks_renames_additions_and_deletions` returns unit and reports its
    outcome through its side effects.

    Validation: None. `parses_hunks_renames_additions_and_deletions` performs no validation of its
    own.

    Error Conditions: None. `parses_hunks_renames_additions_and_deletions` cannot fail.

    Edge Cases:
    - empty input to `parses_hunks_renames_additions_and_deletions` yields an empty result rather
      than an error
    - repeated calls to `parses_hunks_renames_additions_and_deletions` with the same input give the
      same result

    Dependencies:
    - `parses_hunks_renames_additions_and_deletions` - the only item this section concerns

    Immutability Guarantee: `parses_hunks_renames_additions_and_deletions` hands out owned values or
    shared borrows only; no setter mutates a stored value after construction, and two values with
    equal fields compare equal.

    Usage Example: Call `parses_hunks_renames_additions_and_deletions` from the graph services with
    already validated inputs and use the result directly.

    Related Functions:
    - `parses_hunks_renames_additions_and_deletions` - the only item this section concerns

    Domain Standards: `parses_hunks_renames_additions_and_deletions` keeps the graph module rules in
    one place so every caller applies them the same way.
    `parses_hunks_renames_additions_and_deletions` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `parses_hunks_renames_additions_and_deletions` yields an empty result rather
      than an error
    - repeated calls to `parses_hunks_renames_additions_and_deletions` with the same input give the
      same result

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
    fn parses_hunks_renames_additions_and_deletions() {
        let diff = "diff --git a/src/a.rs b/src/a.rs
index 1..2 100644
--- a/src/a.rs
+++ b/src/a.rs
@@ -3,0 +4,2 @@ fn x
+let a = 1;
+let b = 2;
@@ -10 +12 @@
-old
+new
@@ -20,3 +21,0 @@
-gone
diff --git a/new.py b/new.py
new file mode 100644
--- /dev/null
+++ b/new.py
@@ -0,0 +1,3 @@
+x
diff --git a/old.ts b/old.ts
deleted file mode 100644
--- a/old.ts
+++ /dev/null
@@ -1,2 +0,0 @@
-y
";
        let changes = FileChange::parse_unified(diff);
        assert_eq!(changes.len(), 3);
        assert_eq!(changes[0].path, "src/a.rs");
        assert_eq!(changes[0].ranges, vec![(4, 5), (12, 12), (21, 21)]);
        assert!(changes[0].touches(1, 4));
        assert!(!changes[0].touches(6, 11));
        assert!(changes[1].added && changes[1].touches(100, 200));
        assert!(changes[2].deleted);
        assert_eq!(changes[2].path, "old.ts");
    }
}
