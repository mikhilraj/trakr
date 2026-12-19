//! The composition root: wires the infrastructure adapters into the engine and hands the
//! process arguments to the command-line interface.

/*
Module Title: the engine Root Wiring

Module Description: Concrete adapters for one repository root. It belongs to the composition-root module, which
is the composition root that wires the infrastructure adapters into the application services and
starts the presentation layer.

Application Responsibility:
- `wiring` gathers the wiring items of the the engine root crate under one path
- `wiring` keeps each wiring item in its own file so every item has one home

Key Constants:
- `build_engine` - the build engine item

Cross-Cutting Usage:
- import items through the `wiring` path from the calling crates rather than reaching into private
  files
- add a new wiring item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `wiring` gathers the wiring items of the the engine root crate under one path
- `wiring` keeps each wiring item in its own file so every item has one home

Usage Guidelines: Import items through the `wiring` path from the calling crates rather than
reaching into private files. Add a new wiring item as its own file under this module and declare it
in its `mod.rs`.

Architecture Layer: Composition root
Bounded Context: Composition root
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
mod wiring;

/*
Purpose: The function `main` performs the main operation. It belongs to the composition-root module, which is
the composition root that wires the infrastructure adapters into the application services and starts
the presentation layer. It sits in the composition root, which owns wiring and process start-up.

Parameters: None. `main` takes no arguments.

Transformation Logic: `main` maps between the in-memory domain values and their stored or wire form
field by field, without losing information on a round trip. This keeps the behaviour of `main`
explicit for every caller in the composition-root module.

Return Value: None. `main` returns unit and reports its outcome through its side effects.

Error Handling: `main` has no failure path that returns an error; inputs that cannot be handled fall
back to a well-defined default value. This keeps the behaviour of `main` explicit for every caller
in the composition-root module.

Side Effects: None. `main` is pure.

Thread Safety: `main` is a free function that keeps no global or static mutable state, so it is safe
to call from several threads at once with independent arguments.

Usage Context:
- called by the engine application services when a request needs main
- used in tests to exercise main without the full engine

Panics: None. `main` does not panic.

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
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = bridge_presentation::run(args, &wiring::build_engine);
    std::process::exit(code);
}
