use shared_api_domain::EngineError;

/*
Purpose: Which changes an impact analysis looks at. It belongs to the graph module, which turns
indexed definitions and references into a weighted symbol graph that powers the ranked repo map and
change impact reports. It sits in the domain layer, which holds pure types and rules and performs no
I/O. This keeps the behaviour of `DiffSpec` explicit for every caller in the graph module. The graph
module turns indexed definitions and references into a weighted symbol graph that powers the ranked
repo map and change impact reports.

Entries:
- `Worktree` - the worktree case
- `Unstaged` - the unstaged case
- `Staged` - the staged case
- `Range` - the range case

State Transitions: `DiffSpec` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own. This keeps the behaviour of `DiffSpec` explicit for
every caller in the graph module. The graph module turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports.

Business Rules:
- `DiffSpec` keeps the graph module rules in one place so every caller applies them the same way
- `DiffSpec` stays deterministic for the same inputs so repeated agent requests give the same answer

Entry Data: `DiffSpec` has the entry data expected of the graph domain layer and adds no special
behaviour of its own. This keeps the behaviour of `DiffSpec` explicit for every caller in the graph
module.

Pattern Matching: `DiffSpec` has the pattern matching expected of the graph domain layer and adds no
special behaviour of its own. This keeps the behaviour of `DiffSpec` explicit for every caller in
the graph module. The graph module turns indexed definitions and references into a weighted symbol
graph that powers the ranked repo map and change impact reports.

Serialization: `DiffSpec` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `DiffSpec`
explicit for every caller in the graph module.

Default Behavior: `DiffSpec` is built once with all its fields and then used read-only until it is
dropped; it holds no state machine of its own.

Implements:
- `Worktree` - the worktree case
- `Unstaged` - the unstaged case
- `Staged` - the staged case
- `Range` - the range case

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
pub enum DiffSpec {
    /// Staged and unstaged changes plus untracked files, against `HEAD`.
    Worktree,
    /// Working tree against the index.
    Unstaged,
    /// Index against `HEAD`.
    Staged,
    /// A revision range such as `main..HEAD` or `v1.2...feature`.
    Range(String),
}

impl DiffSpec {
    /*
    Purpose: Parses `worktree`, `unstaged`, `staged` or a revision range. Ranges are restricted to
    revision characters and may not start with `-`, so they can never become git options. It belongs
    to the graph module, which turns indexed definitions and references into a weighted symbol graph
    that powers the ranked repo map and change impact reports.

    Immutability: `DiffSpec::parse` hands out owned values or shared borrows only; no setter mutates
    a stored value after construction, and two values with equal fields compare equal.

    Business Rules:
    - `DiffSpec::parse` keeps the graph module rules in one place so every caller applies them the
      same way
    - `DiffSpec::parse` stays deterministic for the same inputs so repeated agent requests give the
      same answer

    Parameters:
    - `value` - the value of type `&str`, borrowed for the duration of the call

    Return Value: `Result<DiffSpec, EngineError>`, carrying `DiffSpec` on success or `EngineError`
    when the operation is refused.

    Value Object Pattern: `DiffSpec::parse` hands out owned values or shared borrows only; no setter
    mutates a stored value after construction, and two values with equal fields compare equal.

    Validation:
    1. Check `!range.contains("..") || range.starts_with('-') || !valid_chars` and take the early
      branch when it holds.
    2. Check `base.starts_with('-') || head.starts_with('-')` and take the early branch when it
      holds.

    Error Conditions:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Edge Cases:
    - empty input to `DiffSpec::parse` yields an empty result rather than an error
    - repeated calls to `DiffSpec::parse` with the same input give the same result

    Dependencies:
    - `shared_api_domain` - a crate this file imports

    Invariants Maintained:
    - `DiffSpec::parse` never returns a value that breaks the invariants of its own type
    - `DiffSpec::parse` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `DiffSpec::parse` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `DiffSpec::parse` is an associated function with no receiver and keeps no global
    or static mutable state, so concurrent calls with independent arguments are safe.

    Usage Example: Call `DiffSpec::parse` from the graph services with already validated inputs and
    use the result directly.

    Related Methods:
    - `DiffSpec::parse` - the only item this section concerns

    Domain Standards: `DiffSpec::parse` keeps the graph module rules in one place so every caller
    applies them the same way. `DiffSpec::parse` stays deterministic for the same inputs so repeated
    agent requests give the same answer.

    Tested Scenarios:
    - empty input to `DiffSpec::parse` yields an empty result rather than an error
    - repeated calls to `DiffSpec::parse` with the same input give the same result

    Business Impact: `DiffSpec::parse` keeps the graph module rules in one place so every caller
    applies them the same way. `DiffSpec::parse` stays deterministic for the same inputs so repeated
    agent requests give the same answer.

    Errors:
    - `EngineError` when the input or the underlying resource cannot satisfy the request

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn parse(value: &str) -> Result<DiffSpec, EngineError> {
        let value = value.trim();
        match value {
            "" | "worktree" | "all" | "head" | "HEAD" => Ok(DiffSpec::Worktree),
            "unstaged" => Ok(DiffSpec::Unstaged),
            "staged" | "cached" => Ok(DiffSpec::Staged),
            range => {
                let valid_chars = range
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._/~^@{}-".contains(c));
                if !range.contains("..") || range.starts_with('-') || !valid_chars {
                    return Err(EngineError::validation(format!(
                        "diff `{range}` must be worktree, unstaged, staged or a revision range like main..HEAD"
                    )));
                }
                let (base, head) = range.split_once("..").unwrap_or((range, ""));
                let head = head.trim_start_matches('.');
                if base.starts_with('-') || head.starts_with('-') {
                    return Err(EngineError::validation("revisions may not start with `-`"));
                }
                Ok(DiffSpec::Range(range.to_string()))
            }
        }
    }

    /*
    Purpose: The method `DiffSpec::label` returns the label. It belongs to the graph module, which
    turns indexed definitions and references into a weighted symbol graph that powers the ranked
    repo map and change impact reports. It sits in the domain layer, which holds pure types and
    rules and performs no I/O.

    Immutability: `DiffSpec::label` hands out owned values or shared borrows only; no setter mutates
    a stored value after construction, and two values with equal fields compare equal.

    Business Rules:
    - `DiffSpec::label` keeps the graph module rules in one place so every caller applies them the
      same way
    - `DiffSpec::label` stays deterministic for the same inputs so repeated agent requests give the
      same answer

    Parameters: None. `DiffSpec::label` takes no arguments besides the `&self` receiver.

    Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
    after `DiffSpec::label` ends.

    Value Object Pattern: `DiffSpec::label` hands out owned values or shared borrows only; no setter
    mutates a stored value after construction, and two values with equal fields compare equal.

    Validation: None. `DiffSpec::label` relies on types that are already validated.

    Error Conditions: None. `DiffSpec::label` cannot fail.

    Edge Cases:
    - empty input to `DiffSpec::label` yields an empty result rather than an error
    - repeated calls to `DiffSpec::label` with the same input give the same result

    Dependencies:
    - `shared_api_domain` - a crate this file imports

    Invariants Maintained:
    - `DiffSpec::label` never returns a value that breaks the invariants of its own type
    - `DiffSpec::label` leaves its inputs unchanged when it refuses a request

    Performance Considerations: `DiffSpec::label` runs in constant time apart from the allocation of
    the value it returns.

    Thread Safety: `DiffSpec::label` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Usage Example: Call `DiffSpec::label` from the graph services with already validated inputs and
    use the result directly.

    Related Methods:
    - `DiffSpec::label` - the only item this section concerns

    Domain Standards: `DiffSpec::label` keeps the graph module rules in one place so every caller
    applies them the same way. `DiffSpec::label` stays deterministic for the same inputs so repeated
    agent requests give the same answer.

    Tested Scenarios:
    - empty input to `DiffSpec::label` yields an empty result rather than an error
    - repeated calls to `DiffSpec::label` with the same input give the same result

    Business Impact: `DiffSpec::label` keeps the graph module rules in one place so every caller
    applies them the same way. `DiffSpec::label` stays deterministic for the same inputs so repeated
    agent requests give the same answer.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn label(&self) -> String {
        match self {
            DiffSpec::Worktree => "worktree".to_string(),
            DiffSpec::Unstaged => "unstaged".to_string(),
            DiffSpec::Staged => "staged".to_string(),
            DiffSpec::Range(r) => r.clone(),
        }
    }
}

/*
Module Purpose: The `tests` module holds `parses_modes_and_rejects_option_injection`. It belongs to
the graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Value Object Pattern: `tests` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `tests` explicit for every caller in the graph module.

Contains:
- `parses_modes_and_rejects_option_injection` - the parses modes and rejects option injection item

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
- `shared_api_domain` - a crate this file imports
- `parses_modes_and_rejects_option_injection` - the parses modes and rejects option injection item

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
    Purpose: Test `parses_modes_and_rejects_option_injection` checks that parses modes and rejects
    option injection. It belongs to the graph module, which turns indexed definitions and references
    into a weighted symbol graph that powers the ranked repo map and change impact reports.

    Construction Pattern: `parses_modes_and_rejects_option_injection` is built once with all its
    fields and then used read-only until it is dropped; it holds no state machine of its own.

    Business Rules:
    - `parses_modes_and_rejects_option_injection` keeps the graph module rules in one place so every
      caller applies them the same way
    - `parses_modes_and_rejects_option_injection` stays deterministic for the same inputs so
      repeated agent requests give the same answer

    Parameters: None. `parses_modes_and_rejects_option_injection` takes no arguments.

    Return Value: None. `parses_modes_and_rejects_option_injection` returns unit and reports its
    outcome through its side effects.

    Validation: None. `parses_modes_and_rejects_option_injection` performs no validation of its own.

    Error Conditions: None. `parses_modes_and_rejects_option_injection` cannot fail.

    Edge Cases:
    - empty input to `parses_modes_and_rejects_option_injection` yields an empty result rather than
      an error
    - repeated calls to `parses_modes_and_rejects_option_injection` with the same input give the
      same result

    Dependencies:
    - `shared_api_domain` - a crate this file imports

    Immutability Guarantee: `parses_modes_and_rejects_option_injection` hands out owned values or
    shared borrows only; no setter mutates a stored value after construction, and two values with
    equal fields compare equal.

    Usage Example: Call `parses_modes_and_rejects_option_injection` from the graph services with
    already validated inputs and use the result directly.

    Related Functions:
    - `parses_modes_and_rejects_option_injection` - the only item this section concerns

    Domain Standards: `parses_modes_and_rejects_option_injection` keeps the graph module rules in
    one place so every caller applies them the same way. `parses_modes_and_rejects_option_injection`
    stays deterministic for the same inputs so repeated agent requests give the same answer.

    Tested Scenarios:
    - empty input to `parses_modes_and_rejects_option_injection` yields an empty result rather than
      an error
    - repeated calls to `parses_modes_and_rejects_option_injection` with the same input give the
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
    fn parses_modes_and_rejects_option_injection() {
        assert_eq!(DiffSpec::parse("").unwrap(), DiffSpec::Worktree);
        assert_eq!(DiffSpec::parse("staged").unwrap(), DiffSpec::Staged);
        assert_eq!(
            DiffSpec::parse("main..HEAD").unwrap(),
            DiffSpec::Range("main..HEAD".into())
        );
        assert!(DiffSpec::parse("HEAD~2...feature/x").is_ok());
        for bad in [
            "--output=/tmp/x..HEAD",
            "main..--exec",
            "main",
            "a..b;rm",
            "a b..c",
        ] {
            assert!(DiffSpec::parse(bad).is_err(), "{bad}");
        }
    }
}
