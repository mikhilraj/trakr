//! The symbol graph: definitions as nodes, by-name references resolved into weighted edges.

use std::collections::{HashMap, VecDeque};

use shared_api_domain::{EdgeKind, Language, SymbolKind};

/*
Purpose: One definition in the graph. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports. It sits in the domain layer, which holds pure types and rules and performs no I/O.
This keeps the behaviour of `GraphNode` explicit for every caller in the graph module. The graph
module turns indexed definitions and references into a weighted symbol graph that powers the ranked
repo map and change impact reports.

Business Rules:
- `GraphNode` keeps the graph module rules in one place so every caller applies them the same way
- `GraphNode` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Aggregate Boundaries: `GraphNode` keeps the aggregate consistent on its own; callers change it only
through its methods. This keeps the behaviour of `GraphNode` explicit for every caller in the graph
module. The graph module turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Invariants:
- every `GraphNode` value is built with all of its fields set, so no half-initialised value exists
- `GraphNode` is changed only through its own methods, which keep its fields consistent

Fields: `GraphNode` has `path` (`String`), `language` (`Language`), `name` (`String`), `kind`
(`SymbolKind`), `start_line` (`u32`), `end_line` (`u32`), `signature` (`String`), `is_public`
(`bool`), `is_test` (`bool`), `parent` (`Option<usize>`). Each field is set once at construction and
read through the value afterwards.

Methods:
- `GraphNode` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `GraphNode`
- `Clone` derived for `GraphNode`
- `PartialEq` derived for `GraphNode`
- `Eq` derived for `GraphNode`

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
pub struct GraphNode {
    pub path: String,
    pub language: Language,
    pub name: String,
    pub kind: SymbolKind,
    pub start_line: u32,
    pub end_line: u32,
    pub signature: String,
    pub is_public: bool,
    pub is_test: bool,
    /// Index of the enclosing node (class, impl, module) in the same graph.
    pub parent: Option<usize>,
}

/*
Purpose: An unresolved reference as stored by the indexer. It belongs to the graph module, which
turns indexed definitions and references into a weighted symbol graph that powers the ranked repo
map and change impact reports. It sits in the domain layer, which holds pure types and rules and
performs no I/O. This keeps the behaviour of `RawReference` explicit for every caller in the graph
module. The graph module turns indexed definitions and references into a weighted symbol graph that
powers the ranked repo map and change impact reports.

Business Rules:
- `RawReference` keeps the graph module rules in one place so every caller applies them the same way
- `RawReference` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Aggregate Boundaries: `RawReference` keeps the aggregate consistent on its own; callers change it
only through its methods. This keeps the behaviour of `RawReference` explicit for every caller in
the graph module. The graph module turns indexed definitions and references into a weighted symbol
graph that powers the ranked repo map and change impact reports.

Invariants:
- every `RawReference` value is built with all of its fields set, so no half-initialised value
  exists
- `RawReference` is changed only through its own methods, which keep its fields consistent

Fields: `RawReference` has `from` (`Option<usize>`), `path` (`String`), `name` (`String`), `kind`
(`EdgeKind`). Each field is set once at construction and read through the value afterwards. This
keeps the behaviour of `RawReference` explicit for every caller in the graph module.

Methods:
- `RawReference` - the only item this section concerns

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `RawReference`
- `Clone` derived for `RawReference`
- `PartialEq` derived for `RawReference`
- `Eq` derived for `RawReference`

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
pub struct RawReference {
    /// Index of the enclosing node, `None` for file-level code.
    pub from: Option<usize>,
    pub path: String,
    pub name: String,
    pub kind: EdgeKind,
}

/// Names with more definitions than this are too generic to resolve (e.g. `new`, `get`).
const MAX_CANDIDATES: usize = 24;
/// Weight of the member → container edge that lets classes inherit their members' rank.
const CONTAINMENT_WEIGHT: f64 = 0.25;
const DAMPING: f64 = 0.85;
const MAX_ITERATIONS: usize = 60;

/// Method names so common across standard libraries that a by-name match says little.
const UBIQUITOUS: [&str; 36] = [
    "new",
    "len",
    "is_empty",
    "get",
    "clone",
    "to_string",
    "from",
    "into",
    "iter",
    "map",
    "push",
    "insert",
    "contains",
    "default",
    "fmt",
    "eq",
    "unwrap",
    "as_str",
    "as_ref",
    "next",
    "collect",
    "join",
    "split",
    "trim",
    "append",
    "remove",
    "pop",
    "keys",
    "values",
    "items",
    "toString",
    "equals",
    "hashCode",
    "filter",
    "forEach",
    "size",
];

/*
Purpose: Edge weight multiplier of a referenced name - descriptive identifiers carry more signal
than short, private, ubiquitous or widely redefined ones. It belongs to the graph module, which
turns indexed definitions and references into a weighted symbol graph that powers the ranked repo
map and change impact reports.

Business Rules Applied:
- `name_weight` keeps the graph module rules in one place so every caller applies them the same way
- `name_weight` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
1. Check `descriptive` and take the early branch when it holds.
2. Check `name.starts_with('_')` and take the early branch when it holds.
3. Check `UBIQUITOUS.contains(&name)` and take the early branch when it holds.
4. Check `definitions > 5` and take the early branch when it holds.

Domain Errors: None. `name_weight` is infallible and returns no `Result`.

Parameters:
- `name` - the name of type `&str`, borrowed for the duration of the call
- `definitions` - the definitions of type `usize`, taken by value

Returns: `f64`, owned by the caller. The caller owns the returned value and may keep it after
`name_weight` ends.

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
fn name_weight(name: &str, definitions: usize) -> f64 {
    let mut weight = 1.0;
    let descriptive =
        name.len() >= 8 && (name.contains('_') || name.chars().skip(1).any(char::is_uppercase));
    if descriptive {
        weight *= 4.0;
    }
    if name.starts_with('_') {
        weight *= 0.2;
    }
    if UBIQUITOUS.contains(&name) {
        weight *= 0.05;
    }
    if definitions > 5 {
        weight *= 0.2;
    }
    weight
}
const TOLERANCE: f64 = 1e-10;

/*
Purpose: `SymbolGraph` is the symbol graph type of the graph domain layer. It belongs to the graph
module, which turns indexed definitions and references into a weighted symbol graph that powers the
ranked repo map and change impact reports. It sits in the domain layer, which holds pure types and
rules and performs no I/O. This keeps the behaviour of `SymbolGraph` explicit for every caller in
the graph module. The graph module turns indexed definitions and references into a weighted symbol
graph that powers the ranked repo map and change impact reports.

Business Rules:
- `SymbolGraph` keeps the graph module rules in one place so every caller applies them the same way
- `SymbolGraph` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Aggregate Boundaries: `SymbolGraph` keeps the aggregate consistent on its own; callers change it
only through its methods. This keeps the behaviour of `SymbolGraph` explicit for every caller in the
graph module. The graph module turns indexed definitions and references into a weighted symbol graph
that powers the ranked repo map and change impact reports.

Invariants:
- every `SymbolGraph` value is built with all of its fields set, so no half-initialised value exists
- `SymbolGraph` is changed only through its own methods, which keep its fields consistent

Fields: `SymbolGraph` has `nodes` (`Vec<GraphNode>`), `callers` (`Vec<Vec<usize>>`). Each field is
set once at construction and read through the value afterwards. This keeps the behaviour of
`SymbolGraph` explicit for every caller in the graph module.

Methods:
- `build` - build
- `nodes` - nodes
- `len` - len
- `is_empty` - is empty
- `find_by_name` - find by name
- `nodes_in_file` - nodes in file
- `callers_of` - callers of
- `callees_of` - callees of
- `rank` - rank
- `callers_within` - callers within
- `qualified_name` - qualified name

Generics: None. No generic parameters.
Lifetimes: None. No explicit lifetimes; elision covers every borrow.

Implements:
- `Debug` derived for `SymbolGraph`
- `Clone` derived for `SymbolGraph`
- `Default` derived for `SymbolGraph`

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, Default)]
pub struct SymbolGraph {
    nodes: Vec<GraphNode>,
    /// `out[u]` = `(v, weight)`: u references v.
    out: Vec<Vec<(usize, f64)>>,
    /// `callers[v]` = nodes that call v.
    callers: Vec<Vec<usize>>,
}

impl SymbolGraph {
    /*
    Purpose: Resolves every call reference by name - same-file definitions win, otherwise every
    definition of that name shares the edge weight. It belongs to the graph module, which turns
    indexed definitions and references into a weighted symbol graph that powers the ranked repo map
    and change impact reports.

    Business Rules Applied:
    - `SymbolGraph::build` keeps the graph module rules in one place so every caller applies them
      the same way
    - `SymbolGraph::build` stays deterministic for the same inputs so repeated agent requests give
      the same answer

    Validation Steps:
    1. Check `node.kind != SymbolKind::Impl` and take the early branch when it holds.
    2. Check `from >= n` and take the early branch when it holds.
    3. Check `local.is_empty()` and take the early branch when it holds.
    4. Check `targets.len() > MAX_CANDIDATES` and take the early branch when it holds.

    Side Effects: None. `SymbolGraph::build` is pure.

    Domain Errors: None. `SymbolGraph::build` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::build` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `SymbolGraph::build` runs in time linear in the size of its input collections and
    allocates only the values it returns.

    Thread Safety: `SymbolGraph::build` is an associated function with no receiver and keeps no
    global or static mutable state, so concurrent calls with independent arguments are safe.

    Business Impact: `SymbolGraph::build` keeps the graph module rules in one place so every caller
    applies them the same way. `SymbolGraph::build` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters:
    - `nodes` - the nodes of type `Vec<GraphNode>`, taken by value
    - `references` - the references of type `Vec<RawReference>`, taken by value

    Returns: `SymbolGraph`, owned by the caller. The caller owns the returned value and may keep it
    after `SymbolGraph::build` ends.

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
    pub fn build(nodes: Vec<GraphNode>, references: Vec<RawReference>) -> SymbolGraph {
        let n = nodes.len();
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, node) in nodes.iter().enumerate() {
            if node.kind != SymbolKind::Impl {
                by_name.entry(node.name.as_str()).or_default().push(i);
            }
        }
        let mut out: Vec<HashMap<usize, f64>> = vec![HashMap::new(); n];
        let mut callers: Vec<Vec<usize>> = vec![Vec::new(); n];
        for reference in &references {
            let (Some(from), EdgeKind::Calls) = (reference.from, reference.kind) else {
                continue;
            };
            if from >= n {
                continue;
            }
            let Some(candidates) = by_name.get(reference.name.as_str()) else {
                continue;
            };
            let local: Vec<usize> = candidates
                .iter()
                .copied()
                .filter(|&c| nodes[c].path == reference.path)
                .collect();
            let targets = if local.is_empty() {
                candidates.clone()
            } else {
                local
            };
            if targets.len() > MAX_CANDIDATES {
                continue;
            }
            let weight = name_weight(&reference.name, candidates.len()) / targets.len() as f64;
            for target in targets {
                if target == from {
                    continue;
                }
                *out[from].entry(target).or_insert(0.0) += weight;
                if !callers[target].contains(&from) {
                    callers[target].push(from);
                }
            }
        }
        for (i, node) in nodes.iter().enumerate() {
            if let Some(parent) = node.parent.filter(|&p| p < n) {
                *out[i].entry(parent).or_insert(0.0) += CONTAINMENT_WEIGHT;
            }
        }
        let out = out
            .into_iter()
            .map(|edges| {
                let mut edges: Vec<(usize, f64)> = edges.into_iter().collect();
                edges.sort_by_key(|e| e.0);
                edges
            })
            .collect();
        SymbolGraph {
            nodes,
            out,
            callers,
        }
    }

    /*
    Purpose: The method `SymbolGraph::nodes` returns the nodes. It belongs to the graph module,
    which turns indexed definitions and references into a weighted symbol graph that powers the
    ranked repo map and change impact reports. It sits in the domain layer, which holds pure types
    and rules and performs no I/O.

    Business Rules Applied:
    - `SymbolGraph::nodes` keeps the graph module rules in one place so every caller applies them
      the same way
    - `SymbolGraph::nodes` stays deterministic for the same inputs so repeated agent requests give
      the same answer

    Validation Steps: None. `SymbolGraph::nodes` relies on types that are already validated.

    Side Effects: None. `SymbolGraph::nodes` is pure.

    Domain Errors: None. `SymbolGraph::nodes` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::nodes` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `SymbolGraph::nodes` runs in constant time apart from the allocation of the value
    it returns.

    Thread Safety: `SymbolGraph::nodes` takes `&self` and does not mutate shared state through it,
    so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::nodes` keeps the graph module rules in one place so every caller
    applies them the same way. `SymbolGraph::nodes` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters: None. `SymbolGraph::nodes` takes no arguments besides the `&self` receiver.

    Returns: `&[GraphNode]`, a borrow tied to the receiver.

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
    pub fn nodes(&self) -> &[GraphNode] {
        &self.nodes
    }

    /*
    Purpose: The method `SymbolGraph::len` returns the len. It belongs to the graph module, which
    turns indexed definitions and references into a weighted symbol graph that powers the ranked
    repo map and change impact reports. It sits in the domain layer, which holds pure types and
    rules and performs no I/O.

    Business Rules Applied:
    - `SymbolGraph::len` keeps the graph module rules in one place so every caller applies them the
      same way
    - `SymbolGraph::len` stays deterministic for the same inputs so repeated agent requests give the
      same answer

    Validation Steps: None. `SymbolGraph::len` relies on types that are already validated.

    Side Effects: None. `SymbolGraph::len` is pure.

    Domain Errors: None. `SymbolGraph::len` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::len` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `SymbolGraph::len` runs in constant time apart from the allocation of the value it
    returns.

    Thread Safety: `SymbolGraph::len` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::len` keeps the graph module rules in one place so every caller
    applies them the same way. `SymbolGraph::len` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters: None. `SymbolGraph::len` takes no arguments besides the `&self` receiver.

    Returns: `usize`, owned by the caller. The caller owns the returned value and may keep it after
    `SymbolGraph::len` ends.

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
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /*
    Purpose: The method `SymbolGraph::is_empty` reports whether the value is empty. It belongs to
    the graph module, which turns indexed definitions and references into a weighted symbol graph
    that powers the ranked repo map and change impact reports. It sits in the domain layer, which
    holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `SymbolGraph::is_empty` keeps the graph module rules in one place so every caller applies them
      the same way
    - `SymbolGraph::is_empty` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Validation Steps: None. `SymbolGraph::is_empty` relies on types that are already validated.

    Side Effects: None. `SymbolGraph::is_empty` is pure.

    Domain Errors: None. `SymbolGraph::is_empty` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::is_empty` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SymbolGraph::is_empty` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `SymbolGraph::is_empty` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::is_empty` keeps the graph module rules in one place so every
    caller applies them the same way. `SymbolGraph::is_empty` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters: None. `SymbolGraph::is_empty` takes no arguments besides the `&self` receiver.

    Returns: `bool`, true when the condition holds and false otherwise.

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
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /*
    Purpose: The method `SymbolGraph::find_by_name` looks up by name. It belongs to the graph
    module, which turns indexed definitions and references into a weighted symbol graph that powers
    the ranked repo map and change impact reports. It sits in the domain layer, which holds pure
    types and rules and performs no I/O.

    Business Rules Applied:
    - `SymbolGraph::find_by_name` keeps the graph module rules in one place so every caller applies
      them the same way
    - `SymbolGraph::find_by_name` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Validation Steps: None. `SymbolGraph::find_by_name` relies on types that are already validated.

    Side Effects: None. `SymbolGraph::find_by_name` is pure.

    Domain Errors: None. `SymbolGraph::find_by_name` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::find_by_name` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SymbolGraph::find_by_name` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `SymbolGraph::find_by_name` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::find_by_name` keeps the graph module rules in one place so every
    caller applies them the same way. `SymbolGraph::find_by_name` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters:
    - `name` - the name of type `&str`, borrowed for the duration of the call

    Returns: `Vec<usize>`, owned by the caller. The caller owns the returned value and may keep it
    after `SymbolGraph::find_by_name` ends.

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
    pub fn find_by_name(&self, name: &str) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&i| self.nodes[i].name == name)
            .collect()
    }

    /*
    Purpose: The method `SymbolGraph::nodes_in_file` computes the nodes in file result from its
    arguments. It belongs to the graph module, which turns indexed definitions and references into a
    weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
    domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `SymbolGraph::nodes_in_file` keeps the graph module rules in one place so every caller applies
      them the same way
    - `SymbolGraph::nodes_in_file` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps: None. `SymbolGraph::nodes_in_file` relies on types that are already validated.

    Side Effects: None. `SymbolGraph::nodes_in_file` is pure.

    Domain Errors: None. `SymbolGraph::nodes_in_file` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::nodes_in_file` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SymbolGraph::nodes_in_file` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `SymbolGraph::nodes_in_file` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::nodes_in_file` keeps the graph module rules in one place so every
    caller applies them the same way. `SymbolGraph::nodes_in_file` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call

    Returns: `Vec<usize>`, owned by the caller. The caller owns the returned value and may keep it
    after `SymbolGraph::nodes_in_file` ends.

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
    pub fn nodes_in_file(&self, path: &str) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&i| self.nodes[i].path == path)
            .collect()
    }

    /*
    Purpose: The method `SymbolGraph::callers_of` computes the callers of result from its arguments.
    It belongs to the graph module, which turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports. It sits in the domain
    layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `SymbolGraph::callers_of` keeps the graph module rules in one place so every caller applies
      them the same way
    - `SymbolGraph::callers_of` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Validation Steps: None. `SymbolGraph::callers_of` relies on types that are already validated.

    Side Effects: None. `SymbolGraph::callers_of` is pure.

    Domain Errors: None. `SymbolGraph::callers_of` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::callers_of` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SymbolGraph::callers_of` runs in constant time apart from the allocation of the
    value it returns.

    Thread Safety: `SymbolGraph::callers_of` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::callers_of` keeps the graph module rules in one place so every
    caller applies them the same way. `SymbolGraph::callers_of` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters:
    - `node` - the node of type `usize`, taken by value

    Returns: `&[usize]`, a borrow tied to the receiver.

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
    pub fn callers_of(&self, node: usize) -> &[usize] {
        self.callers.get(node).map_or(&[], Vec::as_slice)
    }

    /*
    Purpose: The method `SymbolGraph::callees_of` computes the callees of result from its arguments.
    It belongs to the graph module, which turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports. It sits in the domain
    layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `SymbolGraph::callees_of` keeps the graph module rules in one place so every caller applies
      them the same way
    - `SymbolGraph::callees_of` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Validation Steps: None. `SymbolGraph::callees_of` relies on types that are already validated.

    Side Effects: None. `SymbolGraph::callees_of` is pure.

    Domain Errors: None. `SymbolGraph::callees_of` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::callees_of` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SymbolGraph::callees_of` runs in time linear in the size of its input collections
    and allocates only the values it returns.

    Thread Safety: `SymbolGraph::callees_of` takes `&self` and does not mutate shared state through
    it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::callees_of` keeps the graph module rules in one place so every
    caller applies them the same way. `SymbolGraph::callees_of` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Parameters:
    - `node` - the node of type `usize`, taken by value

    Returns: `impl Iterator<Item = usize> + '_`, owned by the caller.

    Generics: None. No generic parameters.
    Lifetimes: `'_` ties the borrowed data to its owner so no reference outlives the value it points
    into.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn callees_of(&self, node: usize) -> impl Iterator<Item = usize> + '_ {
        self.out
            .get(node)
            .into_iter()
            .flatten()
            .map(|&(v, _)| v)
            .filter(move |&v| self.nodes[node].parent != Some(v))
    }

    /*
    Purpose: Personalized PageRank. `personalization` is renormalized; an all-zero vector means
    uniform teleportation (plain PageRank). Dangling mass returns to the personalization. It belongs
    to the graph module, which turns indexed definitions and references into a weighted symbol graph
    that powers the ranked repo map and change impact reports.

    Business Rules Applied:
    - `SymbolGraph::rank` keeps the graph module rules in one place so every caller applies them the
      same way
    - `SymbolGraph::rank` stays deterministic for the same inputs so repeated agent requests give
      the same answer

    Validation Steps:
    1. Check `n == 0` and take the early branch when it holds.
    2. Check `total > 0.0` and take the early branch when it holds.
    3. Check `total < 1.0` and take the early branch when it holds.
    4. Check `total <= 0.0` and take the early branch when it holds.

    Side Effects: None. `SymbolGraph::rank` is pure.

    Domain Errors: None. `SymbolGraph::rank` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::rank` are well-typed values;
    after a successful call the result satisfies the invariants of its type and the inputs are
    unchanged.

    Performance: `SymbolGraph::rank` runs in time linear in the size of its input collections and
    allocates only the values it returns.

    Thread Safety: `SymbolGraph::rank` takes `&self` and does not mutate shared state through it, so
    concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::rank` keeps the graph module rules in one place so every caller
    applies them the same way. `SymbolGraph::rank` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Parameters:
    - `personalization` - the personalization of type `&[f64]`, borrowed for the duration of the
      call

    Returns: `Vec<f64>`, owned by the caller. The caller owns the returned value and may keep it
    after `SymbolGraph::rank` ends.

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
    pub fn rank(&self, personalization: &[f64]) -> Vec<f64> {
        let n = self.nodes.len();
        if n == 0 {
            return Vec::new();
        }
        let total: f64 = personalization.iter().take(n).filter(|w| **w > 0.0).sum();
        let p: Vec<f64> = if total > 0.0 {
            (0..n)
                .map(|i| personalization.get(i).copied().unwrap_or(0.0).max(0.0) / total)
                .collect()
        } else {
            vec![1.0 / n as f64; n]
        };
        let out_totals: Vec<f64> = self
            .out
            .iter()
            .map(|edges| edges.iter().map(|e| e.1).sum())
            .collect();
        let mut rank = p.clone();
        for _ in 0..MAX_ITERATIONS {
            let mut next = vec![0.0; n];
            let mut dangling = 0.0;
            for u in 0..n {
                // Weak edges (total weight below 1) pass only that fraction of the node's
                // rank; the rest teleports, so a lone ubiquitous call cannot drain a node.
                let total = out_totals[u];
                if total < 1.0 {
                    dangling += rank[u] * (1.0 - total);
                }
                if total <= 0.0 {
                    continue;
                }
                let share = DAMPING * rank[u] / total.max(1.0);
                for &(v, w) in &self.out[u] {
                    next[v] += share * w;
                }
            }
            let teleport = DAMPING * dangling + (1.0 - DAMPING);
            for v in 0..n {
                next[v] += teleport * p[v];
            }
            let delta: f64 = next.iter().zip(&rank).map(|(a, b)| (a - b).abs()).sum();
            rank = next;
            if delta < TOLERANCE {
                break;
            }
        }
        rank
    }

    /*
    Purpose: Breadth-first walk over reverse call edges - every transitive caller of `seeds` within
    `depth` hops, with its distance. Seeds themselves are excluded. It belongs to the graph module,
    which turns indexed definitions and references into a weighted symbol graph that powers the
    ranked repo map and change impact reports.

    Business Rules Applied:
    - `SymbolGraph::callers_within` keeps the graph module rules in one place so every caller
      applies them the same way
    - `SymbolGraph::callers_within` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps:
    1. Check `d >= depth` and take the early branch when it holds.
    2. Check `let std::collections::hash_map::Entry::Vacant(slot) = distance.entry(caller)` and take
      the early branch when it holds.

    Side Effects: None. `SymbolGraph::callers_within` is pure.

    Domain Errors: None. `SymbolGraph::callers_within` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::callers_within` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SymbolGraph::callers_within` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `SymbolGraph::callers_within` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::callers_within` keeps the graph module rules in one place so
    every caller applies them the same way. `SymbolGraph::callers_within` stays deterministic for
    the same inputs so repeated agent requests give the same answer.

    Parameters:
    - `seeds` - the seeds of type `&[usize]`, borrowed for the duration of the call
    - `depth` - the depth of type `usize`, taken by value

    Returns: `Vec<(usize, usize)>`, owned by the caller.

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
    pub fn callers_within(&self, seeds: &[usize], depth: usize) -> Vec<(usize, usize)> {
        let mut distance: HashMap<usize, usize> = seeds.iter().map(|&s| (s, 0)).collect();
        let mut queue: VecDeque<usize> = seeds.iter().copied().collect();
        let mut out = Vec::new();
        while let Some(node) = queue.pop_front() {
            let d = distance[&node];
            if d >= depth {
                continue;
            }
            for &caller in self.callers_of(node) {
                if let std::collections::hash_map::Entry::Vacant(slot) = distance.entry(caller) {
                    slot.insert(d + 1);
                    out.push((caller, d + 1));
                    queue.push_back(caller);
                }
            }
        }
        out
    }

    /*
    Purpose: The display name of a node qualified by its container, e.g. `Store.load`. It belongs to
    the graph module, which turns indexed definitions and references into a weighted symbol graph
    that powers the ranked repo map and change impact reports. It sits in the domain layer, which
    holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `SymbolGraph::qualified_name` keeps the graph module rules in one place so every caller
      applies them the same way
    - `SymbolGraph::qualified_name` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps:
    1. Check `parent.kind != SymbolKind::Module =>` and take the early branch when it holds.

    Side Effects: None. `SymbolGraph::qualified_name` is pure.

    Domain Errors: None. `SymbolGraph::qualified_name` is infallible and returns no `Result`.

    Pre/Post Conditions: Before the call the inputs of `SymbolGraph::qualified_name` are well-typed
    values; after a successful call the result satisfies the invariants of its type and the inputs
    are unchanged.

    Performance: `SymbolGraph::qualified_name` runs in time linear in the size of its input
    collections and allocates only the values it returns.

    Thread Safety: `SymbolGraph::qualified_name` takes `&self` and does not mutate shared state
    through it, so concurrent calls on a shared reference are as safe as the receiver type allows.

    Business Impact: `SymbolGraph::qualified_name` keeps the graph module rules in one place so
    every caller applies them the same way. `SymbolGraph::qualified_name` stays deterministic for
    the same inputs so repeated agent requests give the same answer.

    Parameters:
    - `node` - the node of type `usize`, taken by value

    Returns: `String`, owned by the caller. The caller owns the returned value and may keep it after
    `SymbolGraph::qualified_name` ends.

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
    pub fn qualified_name(&self, node: usize) -> String {
        let n = &self.nodes[node];
        match n.parent.map(|p| &self.nodes[p]) {
            Some(parent) if parent.kind != SymbolKind::Module => {
                format!("{}.{}", parent.name, n.name)
            }
            _ => n.name.clone(),
        }
    }
}

/*
Module Title: Graph Domain Tests

Module Description: The `tests` module holds `node`, `call`, `sample`,
`same_file_definitions_win_resolution`, `pagerank_sums_to_one_and_favors_hubs`,
`personalization_shifts_rank_toward_focus`. It belongs to the graph module, which turns indexed
definitions and references into a weighted symbol graph that powers the ranked repo map and change
impact reports.

Domain Responsibility:
- `tests` gathers the tests items of the graph domain crate under one path
- `tests` keeps each tests item in its own file so every item has one home

Key Aggregates:
- `node` - the node item
- `call` - the call item
- `sample` - the sample item
- `same_file_definitions_win_resolution` - the same file definitions win resolution item
- `pagerank_sums_to_one_and_favors_hubs` - the pagerank sums to one and favors hubs item
- `personalization_shifts_rank_toward_focus` - the personalization shifts rank toward focus item
- `reverse_reach_respects_depth` - the reverse reach respects depth item
- `containment_edges_feed_rank_and_qualified_names` - the containment edges feed rank and qualified
  names item

Business Rules:
- items under `tests` depend only on the layers below the domain layer
- each file under `tests` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Graph context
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

    /*
    Purpose: Test `node` checks that node. It belongs to the graph module, which turns indexed
    definitions and references into a weighted symbol graph that powers the ranked repo map and
    change impact reports. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Business Rules Applied:
    - `node` keeps the graph module rules in one place so every caller applies them the same way
    - `node` stays deterministic for the same inputs so repeated agent requests give the same answer

    Validation Steps: None. `node` relies on types that are already validated.

    Domain Errors: None. `node` is infallible and returns no `Result`.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `name` - the name of type `&str`, borrowed for the duration of the call
    - `kind` - the kind of type `SymbolKind`, taken by value
    - `parent` - the parent of type `Option<usize>`, taken by value

    Returns: `GraphNode`, owned by the caller. The caller owns the returned value and may keep it
    after `node` ends.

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
    fn node(path: &str, name: &str, kind: SymbolKind, parent: Option<usize>) -> GraphNode {
        GraphNode {
            path: path.into(),
            language: Language::Rust,
            name: name.into(),
            kind,
            start_line: 1,
            end_line: 2,
            signature: format!("fn {name}()"),
            is_public: true,
            is_test: kind == SymbolKind::Test,
            parent,
        }
    }

    /*
    Purpose: Test `call` checks that call. It belongs to the graph module, which turns indexed
    definitions and references into a weighted symbol graph that powers the ranked repo map and
    change impact reports. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Business Rules Applied:
    - `call` keeps the graph module rules in one place so every caller applies them the same way
    - `call` stays deterministic for the same inputs so repeated agent requests give the same answer

    Validation Steps: None. `call` relies on types that are already validated.

    Domain Errors: None. `call` is infallible and returns no `Result`.

    Parameters:
    - `from` - the from of type `usize`, taken by value
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `name` - the name of type `&str`, borrowed for the duration of the call

    Returns: `RawReference`, owned by the caller. The caller owns the returned value and may keep it
    after `call` ends.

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
    fn call(from: usize, path: &str, name: &str) -> RawReference {
        RawReference {
            from: Some(from),
            path: path.into(),
            name: name.into(),
            kind: EdgeKind::Calls,
        }
    }

    /*
    Purpose: 0 main -> 1 parse -> 2 lex ; 3 util -> 2 lex ; 4 test -> 1 parse ; 5 other.rs:lex. It
    belongs to the graph module, which turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports.

    Business Rules Applied:
    - `sample` keeps the graph module rules in one place so every caller applies them the same way
    - `sample` stays deterministic for the same inputs so repeated agent requests give the same
      answer

    Validation Steps: None. `sample` relies on types that are already validated.

    Domain Errors: None. `sample` is infallible and returns no `Result`.

    Parameters: None. `sample` takes no arguments.

    Returns: `SymbolGraph`, owned by the caller. The caller owns the returned value and may keep it
    after `sample` ends.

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
    fn sample() -> SymbolGraph {
        SymbolGraph::build(
            vec![
                node("a.rs", "main", SymbolKind::Function, None),
                node("a.rs", "parse", SymbolKind::Function, None),
                node("a.rs", "lex", SymbolKind::Function, None),
                node("b.rs", "util", SymbolKind::Function, None),
                node("t.rs", "parses", SymbolKind::Test, None),
                node("other.rs", "lex", SymbolKind::Function, None),
            ],
            vec![
                call(0, "a.rs", "parse"),
                call(1, "a.rs", "lex"),
                call(3, "b.rs", "lex"),
                call(4, "t.rs", "parse"),
                call(0, "a.rs", "missing"),
            ],
        )
    }

    /*
    Purpose: Test `same_file_definitions_win_resolution` checks that same file definitions win
    resolution. It belongs to the graph module, which turns indexed definitions and references into
    a weighted symbol graph that powers the ranked repo map and change impact reports. It sits in
    the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `same_file_definitions_win_resolution` keeps the graph module rules in one place so every
      caller applies them the same way
    - `same_file_definitions_win_resolution` stays deterministic for the same inputs so repeated
      agent requests give the same answer

    Validation Steps: None. `same_file_definitions_win_resolution` relies on types that are already
    validated.

    Domain Errors: None. `same_file_definitions_win_resolution` is infallible and returns no
    `Result`.

    Parameters: None. `same_file_definitions_win_resolution` takes no arguments.

    Returns: None. `same_file_definitions_win_resolution` returns unit and reports its outcome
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
    fn same_file_definitions_win_resolution() {
        let g = sample();
        assert_eq!(g.callees_of(1).collect::<Vec<_>>(), vec![2]);
        // b.rs has no local `lex`, so both definitions share the edge.
        assert_eq!(g.callees_of(3).collect::<Vec<_>>(), vec![2, 5]);
        assert_eq!(g.callers_of(2), &[1, 3]);
    }

    /*
    Purpose: Test `pagerank_sums_to_one_and_favors_hubs` checks that pagerank sums to one and favors
    hubs. It belongs to the graph module, which turns indexed definitions and references into a
    weighted symbol graph that powers the ranked repo map and change impact reports. It sits in the
    domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `pagerank_sums_to_one_and_favors_hubs` keeps the graph module rules in one place so every
      caller applies them the same way
    - `pagerank_sums_to_one_and_favors_hubs` stays deterministic for the same inputs so repeated
      agent requests give the same answer

    Validation Steps: None. `pagerank_sums_to_one_and_favors_hubs` relies on types that are already
    validated.

    Domain Errors: None. `pagerank_sums_to_one_and_favors_hubs` is infallible and returns no
    `Result`.

    Parameters: None. `pagerank_sums_to_one_and_favors_hubs` takes no arguments.

    Returns: None. `pagerank_sums_to_one_and_favors_hubs` returns unit and reports its outcome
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
    fn pagerank_sums_to_one_and_favors_hubs() {
        let g = sample();
        let rank = g.rank(&[]);
        let sum: f64 = rank.iter().sum();
        assert!((sum - 1.0).abs() < 1e-6, "{sum}");
        assert!(rank[2] > rank[0], "lex is called by two nodes");
        assert!(rank[1] > rank[3]);
    }

    /*
    Purpose: Test `personalization_shifts_rank_toward_focus` checks that personalization shifts rank
    toward focus. It belongs to the graph module, which turns indexed definitions and references
    into a weighted symbol graph that powers the ranked repo map and change impact reports. It sits
    in the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `personalization_shifts_rank_toward_focus` keeps the graph module rules in one place so every
      caller applies them the same way
    - `personalization_shifts_rank_toward_focus` stays deterministic for the same inputs so repeated
      agent requests give the same answer

    Validation Steps: None. `personalization_shifts_rank_toward_focus` relies on types that are
    already validated.

    Domain Errors: None. `personalization_shifts_rank_toward_focus` is infallible and returns no
    `Result`.

    Parameters: None. `personalization_shifts_rank_toward_focus` takes no arguments.

    Returns: None. `personalization_shifts_rank_toward_focus` returns unit and reports its outcome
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
    fn personalization_shifts_rank_toward_focus() {
        let g = sample();
        let mut focus = vec![0.0; g.len()];
        focus[3] = 1.0;
        let personalized = g.rank(&focus);
        let plain = g.rank(&[]);
        assert!(personalized[3] > plain[3]);
        assert!(personalized[5] > plain[5], "util's callee gains rank");
    }

    /*
    Purpose: Test `reverse_reach_respects_depth` checks that reverse reach respects depth. It
    belongs to the graph module, which turns indexed definitions and references into a weighted
    symbol graph that powers the ranked repo map and change impact reports. It sits in the domain
    layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `reverse_reach_respects_depth` keeps the graph module rules in one place so every caller
      applies them the same way
    - `reverse_reach_respects_depth` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps: None. `reverse_reach_respects_depth` relies on types that are already
    validated.

    Domain Errors: None. `reverse_reach_respects_depth` is infallible and returns no `Result`.

    Parameters: None. `reverse_reach_respects_depth` takes no arguments.

    Returns: None. `reverse_reach_respects_depth` returns unit and reports its outcome through its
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
    fn reverse_reach_respects_depth() {
        let g = sample();
        let mut reach = g.callers_within(&[2], 1);
        reach.sort();
        assert_eq!(reach, vec![(1, 1), (3, 1)]);
        let mut reach = g.callers_within(&[2], 3);
        reach.sort();
        assert_eq!(reach, vec![(0, 2), (1, 1), (3, 1), (4, 2)]);
    }

    /*
    Purpose: Test `containment_edges_feed_rank_and_qualified_names` checks that containment edges
    feed rank and qualified names. It belongs to the graph module, which turns indexed definitions
    and references into a weighted symbol graph that powers the ranked repo map and change impact
    reports. It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `containment_edges_feed_rank_and_qualified_names` keeps the graph module rules in one place so
      every caller applies them the same way
    - `containment_edges_feed_rank_and_qualified_names` stays deterministic for the same inputs so
      repeated agent requests give the same answer

    Validation Steps: None. `containment_edges_feed_rank_and_qualified_names` relies on types that
    are already validated.

    Domain Errors: None. `containment_edges_feed_rank_and_qualified_names` is infallible and returns
    no `Result`.

    Parameters: None. `containment_edges_feed_rank_and_qualified_names` takes no arguments.

    Returns: None. `containment_edges_feed_rank_and_qualified_names` returns unit and reports its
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
    fn containment_edges_feed_rank_and_qualified_names() {
        let g = SymbolGraph::build(
            vec![
                node("s.py", "Store", SymbolKind::Class, None),
                node("s.py", "load", SymbolKind::Method, Some(0)),
            ],
            vec![],
        );
        assert_eq!(g.qualified_name(1), "Store.load");
        let rank = g.rank(&[]);
        assert!(rank[0] > rank[1]);
        assert_eq!(g.callees_of(1).count(), 0, "containment is not a call");
    }
}
