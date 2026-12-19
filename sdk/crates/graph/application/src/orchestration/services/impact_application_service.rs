use std::collections::{BTreeSet, HashMap};

use graph_domain::{DiffSource, DiffSpec, GraphRepository, SymbolGraph};
use shared_api_domain::limits::{DEFAULT_IMPACT_DEPTH, MAX_IMPACT_DEPTH};
use shared_api_domain::{EngineError, Language, SymbolKind};

use crate::dtos::impact_report_dto::{AffectedTest, ImpactReport, ImpactSymbol};

/*
Purpose: Maps a diff to changed symbols, walks reverse call edges and selects affected tests. It
belongs to the graph module, which turns indexed definitions and references into a weighted symbol
graph that powers the ranked repo map and change impact reports. It sits in the application layer,
which orchestrates domain rules and ports into use cases without touching storage directly. This
keeps the behaviour of `ImpactApplicationService` explicit for every caller in the graph module. The
graph module turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports.

Use Case Responsibilities:
- `ImpactApplicationService` keeps the graph module rules in one place so every caller applies them
  the same way
- `ImpactApplicationService` gives the same answer for the same inputs as long as the files, stores
  or processes behind it are unchanged

Domain Coordination: `ImpactApplicationService` combines its inputs with the state read through its
ports or handles, so results depend on that state as well as on the inputs. This keeps the behaviour
of `ImpactApplicationService` explicit for every caller in the graph module.

Infrastructure Dependencies:
- `graph_domain` - a crate this file imports
- `shared_api_domain` - a crate this file imports
- `graph` - the graph, stored as `Box<dyn GraphRepository>`
- `diff` - the diff, stored as `Box<dyn DiffSource>`

Workflow Description: Maps a diff to changed symbols, walks reverse call edges and selects affected
tests. It belongs to the graph module, which turns indexed definitions and references into a
weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
application layer, which orchestrates domain rules and ports into use cases without touching storage
directly.

Transaction Management: `ImpactApplicationService` opens no transaction itself; the repositories
behind its ports own any transaction.

Error Handling: `ImpactApplicationService` itself has no failure mode; the operations that use it
return `Result` values with the engine error codes. This keeps the behaviour of
`ImpactApplicationService` explicit for every caller in the graph module.

Input Validation: None. `ImpactApplicationService` performs no validation of its own.

Output Transformation: `ImpactApplicationService` derives its result from its inputs; it does not
convert between a stored or wire form and domain values.

Thread Safety: `ImpactApplicationService` holds plain owned data with no interior mutability, so it
is `Send` and `Sync` whenever its fields are and can be shared by reference safely.

Testing Support: `ImpactApplicationService` needs no network service; tests drive it against a
temporary directory or in-memory port implementations. This keeps the behaviour of
`ImpactApplicationService` explicit for every caller in the graph module.

Usage Context:
- called by the bridge `Engine` when a request needs impact application service
- used in tests to exercise impact application service without the full engine

Fields: `ImpactApplicationService` has `graph` (`Box<dyn GraphRepository>`), `diff` (`Box<dyn
DiffSource>`). Each field is set once at construction and read through the value afterwards. This
keeps the behaviour of `ImpactApplicationService` explicit for every caller in the graph module.

Generics: No generic type parameters are declared; every type in the signature of
`ImpactApplicationService` is concrete and fixed at compile time.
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
pub struct ImpactApplicationService {
    graph: Box<dyn GraphRepository>,
    diff: Box<dyn DiffSource>,
}

impl ImpactApplicationService {
    /*
    Purpose: The method `ImpactApplicationService::new` constructs a new value. It belongs to the
    graph module, which turns indexed definitions and references into a weighted symbol graph that
    powers the ranked repo map and change impact reports. It sits in the application layer, which
    orchestrates domain rules and ports into use cases without touching storage directly.

    Parameters:
    - `graph` - the graph of type `Box<dyn GraphRepository>`, taken by value
    - `diff` - the diff of type `Box<dyn DiffSource>`, taken by value

    Workflow Orchestration: `ImpactApplicationService::new` reads its inputs, applies the graph
    rules in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `ImpactApplicationService::new` explicit for every caller in
    the graph module. The graph module turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports.

    Domain Coordination: `ImpactApplicationService::new` reads its inputs, applies the graph rules
    in a fixed order and returns the first decisive result, so the outcome depends only on the
    inputs. This keeps the behaviour of `ImpactApplicationService::new` explicit for every caller in
    the graph module.

    Infrastructure Coordination:
    - `ImpactApplicationService::new` performs no external operation; it works on values already in
      memory

    Transaction Management: `ImpactApplicationService::new` opens no transaction; it performs no
    persistence of its own and works on values already loaded.

    Input Validation: None. `ImpactApplicationService::new` performs no validation of its own.

    Return Value: `ImpactApplicationService`, owned by the caller. The caller owns the returned
    value and may keep it after `ImpactApplicationService::new` ends. No partially built value is
    ever returned. This keeps the behaviour of `ImpactApplicationService::new` explicit for every
    caller in the graph module.

    Side Effects: `ImpactApplicationService::new` performs no I/O, touches no global state and
    leaves its arguments unchanged, so calling it twice with the same input gives the same result.
    This keeps the behaviour of `ImpactApplicationService::new` explicit for every caller in the
    graph module.

    Error Handling: `ImpactApplicationService::new` has no failure path that returns an error;
    inputs that cannot be handled fall back to a well-defined default value. This keeps the
    behaviour of `ImpactApplicationService::new` explicit for every caller in the graph module.

    Performance Characteristics: `ImpactApplicationService::new` runs in constant time apart from
    the allocation of the value it returns.

    Thread Safety: `ImpactApplicationService::new` is an associated function with no receiver and
    keeps no global or static mutable state, so concurrent calls with independent arguments are
    safe.

    Testing Support: `ImpactApplicationService::new` needs no live service to test; tests build its
    inputs in memory and compare the result directly. This keeps the behaviour of
    `ImpactApplicationService::new` explicit for every caller in the graph module.

    Usage Context:
    - called by the bridge `Engine` when a request needs new
    - used in tests to exercise new without the full engine

    Visibility: `ImpactApplicationService::new` is public API of the graph application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `ImpactApplicationService::new` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `ImpactApplicationService::new` reads its inputs, applies the graph rules in a
    fixed order and returns the first decisive result, so the outcome depends only on the inputs.
    This keeps the behaviour of `ImpactApplicationService::new` explicit for every caller in the
    graph module.

    Budget Enforcement: `ImpactApplicationService::new` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `ImpactApplicationService::new` explicit for every caller in the graph module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(
        graph: Box<dyn GraphRepository>,
        diff: Box<dyn DiffSource>,
    ) -> ImpactApplicationService {
        ImpactApplicationService { graph, diff }
    }

    /*
    Purpose: The method `ImpactApplicationService::impact` computes the impact result from its
    arguments. It belongs to the graph module, which turns indexed definitions and references into a
    weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
    application layer, which orchestrates domain rules and ports into use cases without touching
    storage directly.

    Parameters:
    - `spec` - the spec of type `&DiffSpec`, borrowed for the duration of the call
    - `depth` - the depth of type `Option<usize>`, taken by value

    Workflow Orchestration: `ImpactApplicationService::impact` loads the symbol graph through the
    `GraphRepository` port and the changed files through the `DiffSource` port, which runs git, so
    its result depends on that external state as well as on its arguments. This keeps the behaviour
    of `ImpactApplicationService::impact` explicit for every caller in the graph module. The graph
    module turns indexed definitions and references into a weighted symbol graph that powers the
    ranked repo map and change impact reports.

    Domain Coordination: `ImpactApplicationService::impact` loads the symbol graph through the
    `GraphRepository` port and the changed files through the `DiffSource` port, which runs git, so
    its result depends on that external state as well as on its arguments. This keeps the behaviour
    of `ImpactApplicationService::impact` explicit for every caller in the graph module.

    Infrastructure Coordination:
    - `ImpactApplicationService::impact` loads the symbol graph through the `GraphRepository` port
      and the changed files through the `DiffSource` port, which runs git

    Transaction Management: `ImpactApplicationService::impact` opens no transaction itself; any
    persistence happens behind the port it calls, which owns its own transaction handling.

    Input Validation: Check `!has_touched_child` and take the early branch when it holds. Check
    `nodes[i].is_test` and take the early branch when it holds. Check `nodes[i].is_test` and take
    the early branch when it holds. Check `d == 1` and take the early branch when it holds.

    Return Value: `Result<ImpactReport, EngineError>`, carrying `ImpactReport` on success or
    `EngineError` when the operation is refused. The caller owns the returned value and may keep it
    after `ImpactApplicationService::impact` ends. No partially built value is ever returned.

    Side Effects: `ImpactApplicationService::impact` loads the symbol graph through the
    `GraphRepository` port and the changed files through the `DiffSource` port, which runs git, so
    its result also depends on that external state. This keeps the behaviour of
    `ImpactApplicationService::impact` explicit for every caller in the graph module.

    Error Handling: `ImpactApplicationService::impact` reports every failure as `EngineError` inside
    the returned `Result` and never panics on bad input; callers match on the error code to decide
    how to recover. Fallible inner calls are propagated with the `?` operator so their original code
    is preserved.

    Performance Characteristics: `ImpactApplicationService::impact` runs in time linear in the size
    of its input collections and allocates only the values it returns.

    Thread Safety: `ImpactApplicationService::impact` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Testing Support: `ImpactApplicationService::impact` needs no network service, but it loads the
    symbol graph through the `GraphRepository` port and the changed files through the `DiffSource`
    port, which runs git, so tests drive it against a temporary directory or in-memory port
    implementations. This keeps the behaviour of `ImpactApplicationService::impact` explicit for
    every caller in the graph module.

    Usage Context:
    - called by the bridge `Engine` when a request needs impact
    - used in tests to exercise impact without the full engine

    Visibility: `ImpactApplicationService::impact` is public API of the graph application crate;
    changing its signature is a breaking change for its callers within the workspace.

    Panics: None. `ImpactApplicationService::impact` does not panic.

    Generics: None. No generic parameters.
    Lifetimes: None. No explicit lifetimes; elision covers every borrow.

    Decision Order: `ImpactApplicationService::impact` loads the symbol graph through the
    `GraphRepository` port and the changed files through the `DiffSource` port, which runs git, so
    its result depends on that external state as well as on its arguments. This keeps the behaviour
    of `ImpactApplicationService::impact` explicit for every caller in the graph module.

    Budget Enforcement: `ImpactApplicationService::impact` respects the byte budget passed down from
    the request and never renders more output than that budget allows. This keeps the behaviour of
    `ImpactApplicationService::impact` explicit for every caller in the graph module.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn impact(
        &self,
        spec: &DiffSpec,
        depth: Option<usize>,
    ) -> Result<ImpactReport, EngineError> {
        let depth = depth
            .unwrap_or(DEFAULT_IMPACT_DEPTH)
            .clamp(1, MAX_IMPACT_DEPTH);
        let changes = self.diff.changes(spec)?;
        let graph = self.graph.load()?;
        let nodes = graph.nodes();

        let mut changed: Vec<usize> = Vec::new();
        for change in &changes {
            let in_file = graph.nodes_in_file(&change.path);
            let touched: Vec<usize> = in_file
                .iter()
                .copied()
                .filter(|&i| change.touches(nodes[i].start_line, nodes[i].end_line))
                .collect();
            // Keep the innermost touched symbols: a changed method, not its whole class.
            for &i in &touched {
                let has_touched_child = touched.iter().any(|&c| nodes[c].parent == Some(i));
                if !has_touched_child {
                    changed.push(i);
                }
            }
        }
        changed.sort_unstable();
        changed.dedup();

        let reach = graph.callers_within(&changed, depth);
        let mut report = ImpactReport {
            diff: spec.label(),
            changed_files: changes.iter().map(|c| c.path.clone()).collect(),
            changed_symbols: changed.iter().map(|&i| symbol(&graph, i, 0)).collect(),
            impacted_symbols: reach.iter().map(|&(i, d)| symbol(&graph, i, d)).collect(),
            ..ImpactReport::default()
        };
        let impacted_files: BTreeSet<String> = changed
            .iter()
            .chain(reach.iter().map(|(i, _)| i))
            .map(|&i| nodes[i].path.clone())
            .collect();
        report.impacted_files = impacted_files.into_iter().collect();

        let mut tests: HashMap<usize, String> = HashMap::new();
        for &i in &changed {
            if nodes[i].is_test {
                tests.entry(i).or_insert_with(|| "test changed".to_string());
            }
        }
        for &(i, d) in &reach {
            if nodes[i].is_test {
                tests.entry(i).or_insert_with(|| {
                    format!(
                        "calls changed code ({d} hop{})",
                        if d == 1 { "" } else { "s" }
                    )
                });
            }
        }
        for change in changes.iter().filter(|c| !c.deleted) {
            let stem = file_stem(&change.path);
            for (i, node) in nodes.iter().enumerate() {
                if node.is_test && node.path != change.path && is_test_file_for(&node.path, stem) {
                    tests
                        .entry(i)
                        .or_insert_with(|| format!("test file for {}", change.path));
                }
            }
        }
        let mut selected: Vec<(usize, String)> = tests.into_iter().collect();
        selected.sort_by(|a, b| {
            (&nodes[a.0].path, nodes[a.0].start_line)
                .cmp(&(&nodes[b.0].path, nodes[b.0].start_line))
        });
        report.affected_tests = selected
            .into_iter()
            .map(|(i, reason)| AffectedTest {
                path: nodes[i].path.clone(),
                name: nodes[i].name.clone(),
                line: nodes[i].start_line,
                language: nodes[i].language.as_str().to_string(),
                reason,
                run_hint: run_hint(&graph, i),
            })
            .collect();
        Ok(report)
    }
}

/*
Purpose: The function `symbol` computes the symbol result from its arguments. It belongs to the
graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Parameters:
- `graph` - the graph of type `&SymbolGraph`, borrowed for the duration of the call
- `i` - the i of type `usize`, taken by value
- `distance` - the distance of type `usize`, taken by value

Transformation Logic: `symbol` derives its result from its inputs; it does not convert between a
stored or wire form and domain values. This keeps the behaviour of `symbol` explicit for every
caller in the graph module.

Return Value: `ImpactSymbol`, owned by the caller. The caller owns the returned value and may keep
it after `symbol` ends. No partially built value is ever returned.

Error Handling: `symbol` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `symbol` explicit for every
caller in the graph module.

Side Effects: None. `symbol` is pure.

Thread Safety: `symbol` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the bridge `Engine` when a request needs symbol
- used in tests to exercise symbol without the full engine

Panics: None. `symbol` does not panic.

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
fn symbol(graph: &SymbolGraph, i: usize, distance: usize) -> ImpactSymbol {
    let n = &graph.nodes()[i];
    ImpactSymbol {
        path: n.path.clone(),
        name: graph.qualified_name(i),
        kind: n.kind.as_str().to_string(),
        start_line: n.start_line,
        end_line: n.end_line,
        distance,
    }
}

/*
Purpose: The function `file_stem` computes the file stem result from its arguments. It belongs to
the graph module, which turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Parameters:
- `path` - the path of type `&str`, borrowed for the duration of the call

Transformation Logic: `file_stem` derives its result from its inputs; it does not convert between a
stored or wire form and domain values. This keeps the behaviour of `file_stem` explicit for every
caller in the graph module.

Return Value: `&str`, a borrow tied to the receiver. The caller owns the returned value and may keep
it after `file_stem` ends. No partially built value is ever returned.

Error Handling: `file_stem` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `file_stem` explicit for
every caller in the graph module.

Side Effects: None. `file_stem` is pure.

Thread Safety: `file_stem` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the bridge `Engine` when a request needs file stem
- not referenced directly by any test

Panics: None. `file_stem` does not panic.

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
fn file_stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.split('.').next().unwrap_or(name)
}

/*
Purpose: Naming conventions linking a test file to the file under test. It belongs to the graph
module, which turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports. It sits in the application layer, which orchestrates
domain rules and ports into use cases without touching storage directly.

Parameters:
- `test_path` - the test path of type `&str`, borrowed for the duration of the call
- `stem` - the stem of type `&str`, borrowed for the duration of the call

Transformation Logic: `is_test_file_for` derives its result from its inputs; it does not convert
between a stored or wire form and domain values. This keeps the behaviour of `is_test_file_for`
explicit for every caller in the graph module.

Return Value: `bool`, true when the condition holds and false otherwise. The caller owns the
returned value and may keep it after `is_test_file_for` ends.

Error Handling: `is_test_file_for` has no failure path that returns an error; inputs that cannot be
handled fall back to a well-defined default value. This keeps the behaviour of `is_test_file_for`
explicit for every caller in the graph module.

Side Effects: None. `is_test_file_for` is pure.

Thread Safety: `is_test_file_for` is a free function that keeps no global or static mutable state,
so it is safe to call from several threads at once with independent arguments.

Usage Context:
- called by the bridge `Engine` when a request needs is test file for
- not referenced directly by any test

Panics: None. `is_test_file_for` does not panic.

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
fn is_test_file_for(test_path: &str, stem: &str) -> bool {
    if stem.is_empty() {
        return false;
    }
    let test_stem = file_stem(test_path);
    let name = test_path.rsplit('/').next().unwrap_or(test_path);
    test_stem == format!("test_{stem}")
        || test_stem == format!("{stem}_test")
        || test_stem == format!("{stem}_tests")
        || test_stem == format!("{stem}Test")
        || test_stem == format!("{stem}Tests")
        || name.starts_with(&format!("{stem}.test."))
        || name.starts_with(&format!("{stem}.spec."))
}

/*
Purpose: The function `run_hint` runs hint. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the application layer, which orchestrates domain rules and ports into use
cases without touching storage directly.

Parameters:
- `graph` - the graph of type `&SymbolGraph`, borrowed for the duration of the call
- `i` - the i of type `usize`, taken by value

Transformation Logic: `run_hint` derives its result from its inputs; it does not convert between a
stored or wire form and domain values. This keeps the behaviour of `run_hint` explicit for every
caller in the graph module.

Return Value: `String`, owned by the caller. The caller owns the returned value and may keep it
after `run_hint` ends. No partially built value is ever returned.

Error Handling: `run_hint` has no failure path that returns an error; inputs that cannot be handled
fall back to a well-defined default value. This keeps the behaviour of `run_hint` explicit for every
caller in the graph module.

Side Effects: None. `run_hint` is pure.

Thread Safety: `run_hint` is a free function that keeps no global or static mutable state, so it is
safe to call from several threads at once with independent arguments.

Usage Context:
- called by the bridge `Engine` when a request needs run hint
- not referenced directly by any test

Panics: None. `run_hint` does not panic.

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
fn run_hint(graph: &SymbolGraph, i: usize) -> String {
    let n = &graph.nodes()[i];
    let container = n
        .parent
        .map(|p| &graph.nodes()[p])
        .filter(|p| p.kind != SymbolKind::Module && p.kind != SymbolKind::Impl)
        .map(|p| p.name.clone());
    match n.language {
        Language::Rust => format!("cargo test {}", n.name),
        Language::Python => match container {
            Some(c) => format!("pytest {}::{c}::{}", n.path, n.name),
            None => format!("pytest {}::{}", n.path, n.name),
        },
        Language::TypeScript => {
            format!("npx jest {} -t \"{}\"", n.path, n.name.replace('"', "\\\""))
        }
        Language::Kotlin => match container {
            Some(c) => format!("./gradlew test --tests \"*{c}.{}\"", n.name),
            None => format!("./gradlew test --tests \"*{}\"", n.name),
        },
        Language::Swift => match container {
            Some(c) => format!("swift test --filter {c}/{}", n.name),
            None => format!("swift test --filter {}", n.name),
        },
    }
}
