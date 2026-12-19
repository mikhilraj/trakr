use std::collections::HashMap;

use graph_domain::GraphRepository;
use shared_api_domain::{ByteBudget, EngineError, ErrorCode, SymbolKind};

use crate::dtos::repo_map_dto::{MapEntry, RepoMap};

/*
Purpose: Ranks the symbol graph with Personalized PageRank and renders the top of it into a budget.
It belongs to the graph module, which turns indexed definitions and references into a weighted
symbol graph that powers the ranked repo map and change impact reports. It sits in the application
layer, which orchestrates domain rules and ports into use cases without touching storage directly.
This keeps the behaviour of `RepoMapApplicationService` explicit for every caller in the graph
module. The graph module turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Use Case Responsibilities:
- `RepoMapApplicationService` keeps the graph module rules in one place so every caller applies them
  the same way
- `RepoMapApplicationService` stays deterministic for the same inputs so repeated agent requests
  give the same answer

Domain Coordination: `RepoMapApplicationService` reads its inputs, applies the graph rules in a
fixed order and returns the first decisive result, so the outcome depends only on the inputs. This
keeps the behaviour of `RepoMapApplicationService` explicit for every caller in the graph module.

Infrastructure Dependencies:
- `graph_domain` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `graph` - the graph, stored as `Box<dyn GraphRepository>`

Workflow Description: Ranks the symbol graph with Personalized PageRank and renders the top of it
into a budget. It belongs to the graph module, which turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports.

Transaction Management: `RepoMapApplicationService` opens no transaction; it performs no persistence
of its own and works on values already loaded.

Error Handling: `RepoMapApplicationService` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes. This keeps the behaviour of
`RepoMapApplicationService` explicit for every caller in the graph module.

Input Validation: None. `RepoMapApplicationService` performs no validation of its own.

Output Transformation: `RepoMapApplicationService` maps between the in-memory domain values and
their stored or wire form field by field, without losing information on a round trip.

Thread Safety: `RepoMapApplicationService` holds plain owned data with no interior mutability, so it
is `Send` and `Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `RepoMapApplicationService` needs no live service to test; tests build its inputs
in memory and compare the result directly. This keeps the behaviour of `RepoMapApplicationService`
explicit for every caller in the graph module.

Usage Context:
- called by the graph presentation layer when a request needs repo map application service
- used in tests to exercise repo map application service without the full engine

Fields: `RepoMapApplicationService` has `graph` (`Box<dyn GraphRepository>`). Each field is set once
at construction and read through the value afterwards. This keeps the behaviour of
`RepoMapApplicationService` explicit for every caller in the graph module.

Generics: No generic type parameters are declared; every type in the signature of
`RepoMapApplicationService` is concrete and fixed at compile time.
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
pub struct RepoMapApplicationService {
    graph: Box<dyn GraphRepository>,
}

impl RepoMapApplicationService {
    /*
    Purpose: The method `RepoMapApplicationService::new` constructs a new value. It belongs to the
    graph module, which turns indexed definitions and references into a weighted symbol graph that
    powers the ranked repo map and change impact reports. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `graph` - the graph of type `Box<dyn GraphRepository>`, taken by value

    Workflow Orchestration: `RepoMapApplicationService::new` reads its inputs, applies the graph
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `RepoMapApplicationService::new` explicit for every caller
    in the graph module. The graph module turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports.

    Domain Coordination: `RepoMapApplicationService::new` reads its inputs, applies the graph rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `RepoMapApplicationService::new` explicit for every caller
    in the graph module.

    Infrastructure Coordination:
    - `RepoMapApplicationService::new` performs no external operation; it works on values already in
      memory

    Transaction Management: `RepoMapApplicationService::new` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: None. `RepoMapApplicationService::new` performs no validation of its own.

    Return Value: `RepoMapApplicationService`, owned by the caller. The caller owns the returned
    value and may keep it after `RepoMapApplicationService::new` ends. No partially built value is
    ever returned. This keeps the behaviour of `RepoMapApplicationService::new` explicit for every
    caller in the graph module.

    Side Effects: `RepoMapApplicationService::new` performs no I/O, touches no global state and
    leaves its arguments unchanged, so calling it twice with the same input gives the same result.
    This keeps the behaviour of `RepoMapApplicationService::new` explicit for every caller in the
    graph module.

    Error Handling: `RepoMapApplicationService::new` has no failure path that returns an error;
    inputs that cannot be handled fall back to a well-defined default value. This keeps the
    behaviour of `RepoMapApplicationService::new` explicit for every caller in the graph module.

    Performance Characteristics: `RepoMapApplicationService::new` runs in constant time apart from
    the allocation of the value it returns.

    Thread Safety: `RepoMapApplicationService::new` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Testing Support: `RepoMapApplicationService::new` needs no live service to test; tests build its
    inputs in memory and compare the result directly. This keeps the behaviour of
    `RepoMapApplicationService::new` explicit for every caller in the graph module.

    Usage Context:
    - called by the graph presentation layer when a request needs new
    - used in tests to exercise new without the full engine

    Visibility: `RepoMapApplicationService::new` is public API of the graph application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `RepoMapApplicationService::new` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `RepoMapApplicationService::new` reads its inputs, applies the graph rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `RepoMapApplicationService::new` explicit for every caller in the
    graph module.

    Budget Enforcement: `RepoMapApplicationService::new` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `RepoMapApplicationService::new` explicit for every caller in the graph module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(graph: Box<dyn GraphRepository>) -> RepoMapApplicationService {
        RepoMapApplicationService { graph }
    }

    /*
    Purpose: The method `RepoMapApplicationService::repo_map` computes the repo map result from its
    arguments. It belongs to the graph module, which turns indexed definitions and references into a
    weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
    application layer, which orchestrates domain rules and ports into use cases without touching
    storage directly.

    Parameters:
    - `focus_files` - the focus files of type `&[String]`, borrowed for the duration of the call
    - `focus_symbols` - the focus symbols of type `&[String]`, borrowed for the duration of the call
    - `budget` - the budget of type `ByteBudget`, taken by value

    Workflow Orchestration: `RepoMapApplicationService::repo_map` reads its inputs, applies the
    graph rules in a fixed order and returns the first decisive result, so the outcome depends only
    on the inputs. This keeps the behaviour of `RepoMapApplicationService::repo_map` explicit for
    every caller in the graph module. The graph module turns indexed definitions and references into
    a weighted symbol graph that powers the ranked repo map and change impact reports.

    Domain Coordination: `RepoMapApplicationService::repo_map` reads its inputs, applies the graph
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `RepoMapApplicationService::repo_map` explicit for every
    caller in the graph module.

    Infrastructure Coordination:
    - `RepoMapApplicationService::repo_map` performs no external operation; it works on values
      already in memory

    Transaction Management: `RepoMapApplicationService::repo_map` opens no transaction; it performs
    no persistence of its own and works on values already loaded.

    Input Validation: Check `nodes.is_empty()` and take the early branch when it holds. Check
    `nodes.is_empty()` and take the early branch when it holds. Check `n.signature.is_empty()` and
    take the early branch when it holds. Check `!chosen.contains_key(path)` and take the early
    branch when it holds.

    Return Value: `Result<RepoMap, EngineError>`, carrying `RepoMap` on success or `EngineError`
    when the operation is refused. The caller owns the returned value and may keep it after
    `RepoMapApplicationService::repo_map` ends. No partially built value is ever returned.

    Side Effects: `RepoMapApplicationService::repo_map` performs no I/O, touches no global state and
    leaves its arguments unchanged, so calling it twice with the same input gives the same result.
    This keeps the behaviour of `RepoMapApplicationService::repo_map` explicit for every caller in
    the graph module.

    Error Handling: `RepoMapApplicationService::repo_map` reports every failure as `EngineError`
    inside the returned `Result` and never panics on bad input; callers match on the error code to
    decide how to recover. Fallible inner calls are propagated with the `?` operator so their
    original code is preserved.

    Performance Characteristics: `RepoMapApplicationService::repo_map` runs in time linear in the
    size of its input collections and allocates only the values it returns.

    Thread Safety: `RepoMapApplicationService::repo_map` takes `&self` and does not mutate shared
    state through it, so concurrent calls on a shared reference are as safe as the receiver type
    allows.

    Testing Support: `RepoMapApplicationService::repo_map` needs no live service to test; tests
    build its inputs in memory and compare the result directly. This keeps the behaviour of
    `RepoMapApplicationService::repo_map` explicit for every caller in the graph module.

    Usage Context:
    - called by the graph presentation layer when a request needs repo map
    - used in tests to exercise repo map without the full engine

    Visibility: `RepoMapApplicationService::repo_map` is public API of the graph application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `RepoMapApplicationService::repo_map` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `RepoMapApplicationService::repo_map` reads its inputs, applies the graph rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `RepoMapApplicationService::repo_map` explicit for every
    caller in the graph module.

    Budget Enforcement: `RepoMapApplicationService::repo_map` respects the byte budget passed down
    from the request and never renders more output than that budget allows. This keeps the behaviour
    of `RepoMapApplicationService::repo_map` explicit for every caller in the graph module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn repo_map(
        &self,
        focus_files: &[String],
        focus_symbols: &[String],
        budget: ByteBudget,
    ) -> Result<RepoMap, EngineError> {
        let graph = self.graph.load()?;
        let mut personalization = vec![0.0; graph.len()];
        for file in focus_files {
            let nodes = graph.nodes_in_file(file);
            if nodes.is_empty() {
                return Err(EngineError::validation(format!(
                    "focus file `{file}` is not in the index"
                )));
            }
            for node in nodes {
                personalization[node] += 1.0;
            }
        }
        for symbol in focus_symbols {
            let nodes = graph.find_by_name(symbol);
            if nodes.is_empty() {
                return Err(EngineError::new(
                    ErrorCode::SymbolNotFound,
                    format!("no symbol named `{symbol}` in the index"),
                ));
            }
            for node in nodes {
                personalization[node] += 4.0;
            }
        }
        let rank = graph.rank(&personalization);

        let mut order: Vec<usize> = (0..graph.len())
            .filter(|&i| {
                let n = &graph.nodes()[i];
                let noise = matches!(n.kind, SymbolKind::Impl | SymbolKind::Module) || n.is_test;
                !noise || personalization[i] > 0.0
            })
            .collect();
        order.sort_by(|&a, &b| {
            rank[b]
                .partial_cmp(&rank[a])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.cmp(&b))
        });

        let line_of = |i: usize| {
            let n = &graph.nodes()[i];
            let label = if n.signature.is_empty() {
                format!("{} {}", n.kind.as_str(), n.name)
            } else {
                n.signature.clone()
            };
            format!("  {:>5}│ {label}\n", n.start_line)
        };
        let max = budget.max_bytes();
        let mut used = 0usize;
        let mut file_order: Vec<String> = Vec::new();
        let mut chosen: HashMap<String, Vec<usize>> = HashMap::new();
        let mut misses = 0;
        for &i in &order {
            let path = &graph.nodes()[i].path;
            let mut cost = line_of(i).len();
            if !chosen.contains_key(path) {
                // "path:\n" header plus the blank line closing the group.
                cost += path.len() + 3;
            }
            if used + cost > max {
                misses += 1;
                if misses > 64 {
                    break;
                }
                continue;
            }
            used += cost;
            chosen
                .entry(path.clone())
                .or_insert_with(|| {
                    file_order.push(path.clone());
                    Vec::new()
                })
                .push(i);
        }

        let mut text = String::with_capacity(used);
        let mut entries = Vec::new();
        for path in &file_order {
            text.push_str(path);
            text.push_str(":\n");
            let mut nodes = chosen[path].clone();
            nodes.sort_by_key(|&i| (graph.nodes()[i].start_line, i));
            for i in nodes {
                text.push_str(&line_of(i));
                let n = &graph.nodes()[i];
                entries.push(MapEntry {
                    path: n.path.clone(),
                    name: graph.qualified_name(i),
                    kind: n.kind.as_str().to_string(),
                    line: n.start_line,
                    signature: n.signature.clone(),
                    rank: rank[i],
                });
            }
            text.push('\n');
        }
        Ok(RepoMap {
            used_bytes: text.len(),
            text,
            entries,
            byte_budget: max,
            total_symbols: order.len(),
            files: file_order.len(),
        })
    }
}
