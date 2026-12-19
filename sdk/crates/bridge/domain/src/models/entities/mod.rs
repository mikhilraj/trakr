/*
Module Title: Bridge Domain Spill Record

Module Description: A tool result too large to return inline, stored whole and paged for search. It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server.

Domain Responsibility:
- `spill_record` gathers the spill record items of the bridge domain crate under one path
- `spill_record` keeps each spill record item in its own file so every item has one home

Key Entities:
- `SpillRecord` - the spill record item
- `new` - the new item
- `paginate` - the paginate item
- `summarize` - the summarize item

Belongs To Aggregate: The spill record aggregate

Business Rules:
- items under `spill_record` depend only on the layers below the domain layer
- each file under `spill_record` holds one primary item named after the file

Architecture Layer: Domain layer
Bounded Context: Bridge context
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
pub mod spill_record;
