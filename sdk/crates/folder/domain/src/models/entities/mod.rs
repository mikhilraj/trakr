/*
Module Title: Folder Domain Fold Record

Module Description: The `fold_record` module holds `FoldRecord`, `lines`. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O.

Domain Responsibility:
- `fold_record` gathers the fold record items of the folder domain crate under one path
- `fold_record` keeps each fold record item in its own file so every item has one home

Key Entities:
- `FoldRecord` - the fold record item
- `lines` - the lines item

Belongs To Aggregate: The fold record aggregate

Business Rules:
- items under `fold_record` depend only on the layers below the domain layer
- each file under `fold_record` holds one primary item named after the file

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
pub mod fold_record;
