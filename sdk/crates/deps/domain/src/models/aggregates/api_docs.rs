//! Ranking and byte-budgeted rendering of a dependency's public API.

use shared_api_domain::{ByteBudget, SymbolKind};

use crate::models::value_objects::api_item::ApiItem;
use crate::models::value_objects::locked_package::LockedPackage;

/*
Purpose: Rendered docs of one package. It belongs to the deps module, which resolves lockfile-exact
dependency versions and serves their documentation from local package caches without network access.
It sits in the domain layer, which holds pure types and rules and performs no I/O. This keeps the
behaviour of `ApiDocs` explicit for every caller in the deps module. The deps module resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. The surrounding crate sits in the domain layer, which holds pure types and rules and
performs no I/O.

Business Rules:
- `ApiDocs` keeps the deps module rules in one place so every caller applies them the same way
- `ApiDocs` stays deterministic for the same inputs so repeated agent requests give the same answer

Aggregate Boundaries: `ApiDocs` keeps the aggregate consistent on its own; callers change it only
through its methods. This keeps the behaviour of `ApiDocs` explicit for every caller in the deps
module. The deps module resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access.

Invariants:
- every `ApiDocs` value is built with all of its fields set, so no half-initialised value exists
- `ApiDocs` is changed only through its own methods, which keep its fields consistent

Fields: `ApiDocs` has `text` (`String`), `shown_items` (`usize`), `total_items` (`usize`),
`used_bytes` (`usize`). Each field is set once at construction and read through the value
afterwards. This keeps the behaviour of `ApiDocs` explicit for every caller in the deps module.

Methods:
- `ApiDocs` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `ApiDocs`
- `Clone` derived for `ApiDocs`
- `PartialEq` derived for `ApiDocs`
- `Eq` derived for `ApiDocs`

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
pub struct ApiDocs {
    pub text: String,
    pub shown_items: usize,
    pub total_items: usize,
    pub used_bytes: usize,
}

/*
Purpose: The function `score` score. It belongs to the deps module, which resolves lockfile-exact
dependency versions and serves their documentation from local package caches without network access.
It sits in the domain layer, which holds pure types and rules and performs no I/O.

Business Rules Applied:
- `score` keeps the deps module rules in one place so every caller applies them the same way
- `score` stays deterministic for the same inputs so repeated agent requests give the same answer

Validation Steps:
1. Check `name == *term` and take the early branch when it holds.
2. Check `name.contains(term.as_str())` and take the early branch when it holds.
3. Check `haystack.contains(term.as_str())` and take the early branch when it holds.
4. Check `!item.doc.is_empty()` and take the early branch when it holds.

Domain Errors: None. `score` is infallible and returns no `Result`.

Parameters:
- `item` - the item of type `&ApiItem`, borrowed for the duration of the call
- `terms` - the terms of type `&[String]`, borrowed for the duration of the call

Returns: `i64`, owned by the caller. The caller owns the returned value and may keep it after
`score` ends.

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
fn score(item: &ApiItem, terms: &[String]) -> i64 {
    let mut score = 0;
    let name = item.name.to_lowercase();
    let haystack = format!(
        "{} {} {}",
        name,
        item.signature.to_lowercase(),
        item.doc.to_lowercase()
    );
    for term in terms {
        if name == *term {
            score += 100;
        } else if name.contains(term.as_str()) {
            score += 40;
        } else if haystack.contains(term.as_str()) {
            score += 10;
        }
    }
    if !item.doc.is_empty() {
        score += 3;
    }
    if item.kind.is_container() {
        score += 2;
    }
    // Shallow paths are the package's front door.
    score - item.path.matches('/').count() as i64
}

/*
Purpose: Orders items by relevance to `query` (all items when it is empty) and renders as many as
fit into `budget`, each as `path:line  signature` followed by its first doc lines. It belongs to the
deps module, which resolves lockfile-exact dependency versions and serves their documentation from
local package caches without network access.

Business Rules Applied:
- `render_api_docs` keeps the deps module rules in one place so every caller applies them the same
  way
- `render_api_docs` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `text.len() + entry.len() > max` and take the early branch when it holds.
2. Check `misses > 32` and take the early branch when it holds.

Domain Errors: None. `render_api_docs` is infallible and returns no `Result`.

Parameters:
- `package` - the package of type `&LockedPackage`, borrowed for the duration of the call
- `items` - the items of type `&[ApiItem]`, borrowed for the duration of the call
- `query` - the query of type `Option<&str>`, taken by value
- `budget` - the budget of type `ByteBudget`, taken by value

Returns: `ApiDocs`, owned by the caller. The caller owns the returned value and may keep it after
`render_api_docs` ends.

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
pub fn render_api_docs(
    package: &LockedPackage,
    items: &[ApiItem],
    query: Option<&str>,
    budget: ByteBudget,
) -> ApiDocs {
    let terms: Vec<String> = query
        .unwrap_or("")
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|t| !t.is_empty())
        .map(str::to_lowercase)
        .collect();
    let mut ranked: Vec<(i64, &ApiItem)> = items
        .iter()
        .filter(|i| i.kind != SymbolKind::Test)
        .map(|i| (score(i, &terms), i))
        .filter(|(s, _)| terms.is_empty() || *s >= 10)
        .collect();
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(a.1.path.cmp(&b.1.path))
            .then(a.1.line.cmp(&b.1.line))
    });

    let header = format!(
        "# {} {} ({}, from {})\n\n",
        package.name,
        package.version,
        package.ecosystem.as_str(),
        package.lockfile
    );
    let max = budget.max_bytes();
    let mut text = header;
    let mut shown = 0;
    let mut misses = 0;
    for (_, item) in &ranked {
        let mut entry = format!("{}:{}  {}\n", item.path, item.line, item.signature);
        for line in item.doc.lines().take(4) {
            entry.push_str("    ");
            entry.push_str(line);
            entry.push('\n');
        }
        entry.push('\n');
        if text.len() + entry.len() > max {
            misses += 1;
            if misses > 32 {
                break;
            }
            continue;
        }
        text.push_str(&entry);
        shown += 1;
    }
    ApiDocs {
        used_bytes: text.len(),
        text,
        shown_items: shown,
        total_items: ranked.len(),
    }
}

/*
Module Title: Deps Domain Tests

Module Description: The `tests` module holds `item`,
`ranks_query_matches_first_and_respects_budget`. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Domain Responsibility:
- `tests` gathers the tests items of the deps domain crate under one path
- `tests` keeps each tests item in its own file so every item has one home

Key Aggregates:
- `item` - the item item
- `ranks_query_matches_first_and_respects_budget` - the ranks query matches first and respects
  budget item

Business Rules:
- items under `tests` depend only on the layers below the domain layer
- each file under `tests` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Deps context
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
    use shared_api_domain::Ecosystem;

    /*
    Purpose: Test `item` checks that item. It belongs to the deps module, which resolves
    lockfile-exact dependency versions and serves their documentation from local package caches
    without network access. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Business Rules Applied:
    - `item` keeps the deps module rules in one place so every caller applies them the same way
    - `item` stays deterministic for the same inputs so repeated agent requests give the same answer

    Validation Steps: None. `item` relies on types that are already validated.

    Domain Errors: None. `item` is infallible and returns no `Result`.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `name` - the name of type `&str`, borrowed for the duration of the call
    - `doc` - the doc of type `&str`, borrowed for the duration of the call

    Returns: `ApiItem`, owned by the caller. The caller owns the returned value and may keep it
    after `item` ends.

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
    fn item(path: &str, name: &str, doc: &str) -> ApiItem {
        ApiItem {
            path: path.into(),
            name: name.into(),
            kind: SymbolKind::Function,
            line: 1,
            signature: format!("pub fn {name}()"),
            doc: doc.into(),
        }
    }

    /*
    Purpose: Test `ranks_query_matches_first_and_respects_budget` checks that ranks query matches
    first and respects budget. It belongs to the deps module, which resolves lockfile-exact
    dependency versions and serves their documentation from local package caches without network
    access. It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `ranks_query_matches_first_and_respects_budget` keeps the deps module rules in one place so
      every caller applies them the same way
    - `ranks_query_matches_first_and_respects_budget` stays deterministic for the same inputs so
      repeated agent requests give the same answer

    Validation Steps: None. `ranks_query_matches_first_and_respects_budget` relies on types that are
    already validated.

    Domain Errors: None. `ranks_query_matches_first_and_respects_budget` is infallible and returns
    no `Result`.

    Parameters: None. `ranks_query_matches_first_and_respects_budget` takes no arguments.

    Returns: None. `ranks_query_matches_first_and_respects_budget` returns unit and reports its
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
    fn ranks_query_matches_first_and_respects_budget() {
        let pkg = LockedPackage {
            ecosystem: Ecosystem::Cargo,
            name: "demo".into(),
            version: "1.0.0".into(),
            lockfile: "Cargo.lock".into(),
            location: None,
        };
        let items = vec![
            item("src/lib.rs", "spawn", "Spawns a task."),
            item("src/deep/x.rs", "block_on", "Runs a future to completion."),
            item("src/lib.rs", "unrelated", ""),
        ];
        let docs = render_api_docs(&pkg, &items, Some("block"), ByteBudget::new(4096).unwrap());
        assert_eq!(docs.total_items, 1);
        assert!(
            docs.text
                .starts_with("# demo 1.0.0 (cargo, from Cargo.lock)")
        );
        assert!(
            docs.text
                .contains("src/deep/x.rs:1  pub fn block_on()\n    Runs a future to completion.")
        );
        let all = render_api_docs(&pkg, &items, None, ByteBudget::new(256).unwrap());
        assert_eq!(all.total_items, 3);
        assert!(all.used_bytes <= 256);
        assert!(all.shown_items >= 1);
    }
}
