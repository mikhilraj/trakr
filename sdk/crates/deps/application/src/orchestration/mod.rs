/*
Module Title: Deps Application Services

Module Description: The `services` module declares `deps_docs_application_service`. It belongs to
the deps module, which resolves lockfile-exact dependency versions and serves their documentation
from local package caches without network access. It sits in the application layer, which
orchestrates domain rules and ports into use cases without touching storage directly.

Handlers Provided:
- `deps_docs_application_service` - the deps docs application service submodule

Handler Naming:
- `services` gathers the services items of the deps application crate under one path
- `services` keeps each services item in its own file so every item has one home

Service Dependencies:
- `deps_docs_application_service` - the deps docs application service submodule
- `services` applies the same rule on every call, independent of call order
- the deps module relies on `services` behaving exactly as described here

Online-Only Handlers:
- `services` gathers the services items of the deps application crate under one path
- `services` keeps each services item in its own file so every item has one home

Architecture Layer: Application layer
Bounded Context: Deps context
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
