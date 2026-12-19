/*
Module Purpose: The `diagnostic_check` module holds `DiagnosticCheck`. It belongs to the bridge
module, which exposes the engine to coding agents through the command-line interface and the stdio
MCP server. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Value Object Pattern: `diagnostic_check` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal. This
keeps the behaviour of `diagnostic_check` explicit for every caller in the bridge module.

Contains:
- `DiagnosticCheck` - the diagnostic check item
- `diagnostic_check` applies the same rule on every call, independent of call order

Immutability Contract: `diagnostic_check` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `diagnostic_check` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `diagnostic_check` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `diagnostic_check` from the bridge services with already validated inputs and
use the result directly.

Domain Context: `diagnostic_check` gathers the diagnostic check items of the bridge domain crate
under one path. `diagnostic_check` keeps each diagnostic check item in its own file so every item
has one home.

Related Modules:
- `DiagnosticCheck` - the diagnostic check item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod diagnostic_check;

/*
Module Purpose: The `host_kind` module holds `HostKind`, `ALL`, `as_str`, `parse`, `config_path`. It
belongs to the bridge module, which exposes the engine to coding agents through the command-line
interface and the stdio MCP server. It sits in the domain layer, which holds pure types and rules
and performs no I/O.

Value Object Pattern: `host_kind` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `host_kind` explicit for every caller in the bridge module.

Contains:
- `HostKind` - the host kind item
- `ALL` - the all item
- `as_str` - the as str item
- `parse` - the parse item
- `config_path` - the config path item

Immutability Contract: `host_kind` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `host_kind` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `host_kind` performs no runtime validation of its own; the types of its inputs
already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `host_kind` from the bridge services with already validated inputs and use the
result directly.

Domain Context: `host_kind` gathers the host kind items of the bridge domain crate under one path.
`host_kind` keeps each host kind item in its own file so every item has one home.

Related Modules:
- `HostKind` - the host kind item
- `ALL` - the all item
- `as_str` - the as str item
- `parse` - the parse item
- `config_path` - the config path item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod host_kind;

/*
Module Purpose: The `server_launch` module holds `ServerLaunch`. It belongs to the bridge module,
which exposes the engine to coding agents through the command-line interface and the stdio MCP
server. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Value Object Pattern: `server_launch` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal. This
keeps the behaviour of `server_launch` explicit for every caller in the bridge module.

Contains:
- `ServerLaunch` - the server launch item
- `server_launch` applies the same rule on every call, independent of call order

Immutability Contract: `server_launch` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `server_launch` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `server_launch` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `server_launch` from the bridge services with already validated inputs and use
the result directly.

Domain Context: `server_launch` gathers the server launch items of the bridge domain crate under one
path. `server_launch` keeps each server launch item in its own file so every item has one home.

Related Modules:
- `ServerLaunch` - the server launch item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod server_launch;

/*
Module Purpose: The `spill_hit` module holds `SpillHit`. It belongs to the bridge module, which
exposes the engine to coding agents through the command-line interface and the stdio MCP server. It
sits in the domain layer, which holds pure types and rules and performs no I/O.

Value Object Pattern: `spill_hit` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `spill_hit` explicit for every caller in the bridge module.

Contains:
- `SpillHit` - the spill hit item
- `spill_hit` applies the same rule on every call, independent of call order

Immutability Contract: `spill_hit` hands out owned values or shared borrows only; no setter mutates
a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `spill_hit` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `spill_hit` performs no runtime validation of its own; the types of its inputs
already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `spill_hit` from the bridge services with already validated inputs and use the
result directly.

Domain Context: `spill_hit` gathers the spill hit items of the bridge domain crate under one path.
`spill_hit` keeps each spill hit item in its own file so every item has one home.

Related Modules:
- `SpillHit` - the spill hit item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod spill_hit;
