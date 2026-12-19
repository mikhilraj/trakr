/*
Module Purpose: The `fold_repository` module holds `FoldRepository`. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O. It exports `FoldRepository`. This keeps the behaviour of `fold_repository` explicit for every
caller in the folder module.

Contract Philosophy: `fold_repository` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`fold_repository` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Key Contracts:
- `FoldRepository` - the fold repository item
- `fold_repository` applies the same rule on every call, independent of call order

Implementation Location: `fold_repository` lives in
`sdk/crates/folder/domain/src/interfaces/repositories/mod.rs`, inside the folder domain crate. This
keeps the behaviour of `fold_repository` explicit for every caller in the folder module.

Usage Patterns: Call `fold_repository` from the folder services with already validated inputs and
use the result directly. This keeps the behaviour of `fold_repository` explicit for every caller in
the folder module. The folder module folds source files into token-budgeted outlines that an agent
can expand back to the exact original text.

Design Principles: `fold_repository` follows the workspace rules for layering, typed errors and no
inline literals, and depends only on the layers below its own. This keeps the behaviour of
`fold_repository` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Related Modules: `FoldRepository` - the fold repository item. This keeps the behaviour of
`fold_repository` explicit for every caller in the folder module. The folder module folds source
files into token-budgeted outlines that an agent can expand back to the exact original text.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod fold_repository;
