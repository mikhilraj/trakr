/*
Module Title: Folder Domain Aggregates

Module Description: The `aggregates` module declares `fold_plan`. It belongs to the folder module,
which folds source files into token-budgeted outlines that an agent can expand back to the exact
original text. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Domain Responsibility:
- `aggregates` gathers the aggregates items of the folder domain crate under one path
- `aggregates` keeps each aggregates item in its own file so every item has one home

Key Aggregates:
- `fold_plan` - the fold plan submodule
- `aggregates` applies the same rule on every call, independent of call order

Business Rules:
- items under `aggregates` depend only on the layers below the domain layer
- each file under `aggregates` holds one primary item named after the file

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
pub mod aggregates;

/*
Module Title: Folder Domain Entities

Module Description: The `entities` module declares `fold_record`. It belongs to the folder module,
which folds source files into token-budgeted outlines that an agent can expand back to the exact
original text. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Domain Responsibility:
- `entities` gathers the entities items of the folder domain crate under one path
- `entities` keeps each entities item in its own file so every item has one home

Key Aggregates:
- `fold_record` - the fold record submodule
- `entities` applies the same rule on every call, independent of call order

Business Rules:
- items under `entities` depend only on the layers below the domain layer
- each file under `entities` holds one primary item named after the file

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
pub mod entities;

/*
Module Title: Folder Domain Value Objects

Module Description: The `value_objects` module declares `fold_region`. It belongs to the folder
module, which folds source files into token-budgeted outlines that an agent can expand back to the
exact original text. It sits in the domain layer, which holds pure types and rules and performs no
I/O.

Domain Responsibility:
- `value_objects` gathers the value objects items of the folder domain crate under one path
- `value_objects` keeps each value objects item in its own file so every item has one home

Key Aggregates:
- `fold_region` - the fold region submodule
- `value_objects` applies the same rule on every call, independent of call order

Business Rules:
- items under `value_objects` depend only on the layers below the domain layer
- each file under `value_objects` holds one primary item named after the file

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
pub mod value_objects;
