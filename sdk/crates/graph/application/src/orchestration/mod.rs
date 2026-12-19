/*
Module Title: Graph Application Services

Module Description: The `services` module declares `impact_application_service`,
`repo_map_application_service`. It belongs to the graph module, which turns indexed definitions and
references into a weighted symbol graph that powers the ranked repo map and change impact reports.

Handlers Provided:
- `impact_application_service` - the impact application service submodule
- `repo_map_application_service` - the repo map application service submodule

Handler Naming:
- `services` gathers the services items of the graph application crate under one path
- `services` keeps each services item in its own file so every item has one home

Service Dependencies:
- `impact_application_service` - the impact application service submodule
- `repo_map_application_service` - the repo map application service submodule
- `services` applies the same rule on every call, independent of call order

Online-Only Handlers:
- `services` gathers the services items of the graph application crate under one path
- `services` keeps each services item in its own file so every item has one home

Architecture Layer: Application layer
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
pub mod services;
