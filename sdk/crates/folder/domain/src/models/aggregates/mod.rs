/*
Module Title: Folder Domain Fold Plan

Module Description: Byte-budgeted folding - keep the targets and their direct neighbors verbatim,
collapse the largest unrelated function bodies into one-line stubs until the file fits. It belongs
to the folder module, which folds source files into token-budgeted outlines that an agent can expand
back to the exact original text.

Domain Responsibility:
- `fold_plan` gathers the fold plan items of the folder domain crate under one path
- `fold_plan` keeps each fold plan item in its own file so every item has one home

Key Aggregates:
- `FoldOutcome` - the fold outcome item
- `saved_bytes` - the saved bytes item
- `FoldPlan` - the fold plan item
- `execute` - the execute item
- `fold_id` - the fold id item
- `unsplice` - the unsplice item
- `find_stub_ids` - the find stub ids item

Business Rules:
- items under `fold_plan` depend only on the layers below the domain layer
- each file under `fold_plan` holds one primary item named after the file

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
pub mod fold_plan;
