//! The composition root: wires the infrastructure adapters into the engine and hands the
//! process arguments to the command-line interface.

/*
Module Title: Engine Root Wiring

Module Description: Concrete adapters for one repository root. It belongs to the composition
root that wires the infrastructure adapters into the application services and
starts the presentation layer.

Application Responsibility:
- `wiring` gathers the wiring items of the engine root crate under one path
- `wiring` keeps each wiring item in its own file so every item has one home

Key Constants:
- `build_engine` - no constants live here; this is the public function that builds the engine

Cross-Cutting Usage:
- import items through the `wiring` path from the calling crates rather than reaching into private
  files
- add a new wiring item as its own file under this module and declare it in its `mod.rs`

Workflow Requirements:
- `wiring` gathers the wiring items of the engine root crate under one path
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
Purpose: The process entry point. It collects the command-line arguments, hands them to the
command-line interface together with the engine factory, and exits the process with the status code
the interface returns. It sits in the composition root, which owns wiring and process start-up.

Parameters: None. `main` takes no arguments; it reads them from `std::env::args`.

Transformation Logic: `main` drops the program name from the process arguments, passes the rest to
`bridge_presentation::run` with `wiring::build_engine` as the engine factory, and turns the returned
code into the process exit status.

Return Value: None. `main` never returns normally; it ends the process with `std::process::exit`.

Error Handling: `main` returns no error value. Failures inside the command are reported by the
command-line interface on standard error and through a non-zero exit status.

Side Effects: `main` reads the process arguments, runs the command-line interface (which may read
and write the workspace, the local stores and the standard streams) and exits the process.

Thread Safety: `main` runs once on the main thread at process start; it keeps no global mutable
state of its own.

Usage Context:
- called by the Rust runtime when the binary starts
- exercised end to end by `sdk/tests/e2e.rs`, which runs the built binary

Panics: None. `main` itself calls no panicking function; the command-line interface reports its
errors through the exit status.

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
