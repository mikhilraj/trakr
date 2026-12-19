/*
Module Purpose: The `api_item` module holds `ApiItem`. It belongs to the deps module, which resolves
lockfile-exact dependency versions and serves their documentation from local package caches without
network access. It sits in the domain layer, which holds pure types and rules and performs no I/O.

Value Object Pattern: `api_item` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal. This keeps the
behaviour of `api_item` explicit for every caller in the deps module.

Contains:
- `ApiItem` - the api item item
- `api_item` applies the same rule on every call, independent of call order

Immutability Contract: `api_item` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `api_item` hands out owned values or shared borrows only; no setter mutates a
stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `api_item` performs no runtime validation of its own; the types of its inputs
already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `api_item` from the deps services with already validated inputs and use the
result directly.

Domain Context: `api_item` gathers the api item items of the deps domain crate under one path.
`api_item` keeps each api item item in its own file so every item has one home.

Related Modules:
- `ApiItem` - the api item item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod api_item;

/*
Module Purpose: The `locked_package` module holds `LockedPackage`, `to_json`, `matches_name`,
`normalize_pypi`. It belongs to the deps module, which resolves lockfile-exact dependency versions
and serves their documentation from local package caches without network access. It sits in the
domain layer, which holds pure types and rules and performs no I/O.

Value Object Pattern: `locked_package` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal. This
keeps the behaviour of `locked_package` explicit for every caller in the deps module.

Contains:
- `LockedPackage` - the locked package item
- `to_json` - the to json item
- `matches_name` - the matches name item
- `normalize_pypi` - the normalize pypi item

Immutability Contract: `locked_package` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `locked_package` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `locked_package` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `locked_package` from the deps services with already validated inputs and use
the result directly.

Domain Context: `locked_package` gathers the locked package items of the deps domain crate under one
path. `locked_package` keeps each locked package item in its own file so every item has one home.

Related Modules:
- `LockedPackage` - the locked package item
- `to_json` - the to json item
- `matches_name` - the matches name item
- `normalize_pypi` - the normalize pypi item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod locked_package;

/*
Module Purpose: The `package_source` module holds `PackageSource`. It belongs to the deps module,
which resolves lockfile-exact dependency versions and serves their documentation from local package
caches without network access. It sits in the domain layer, which holds pure types and rules and
performs no I/O.

Value Object Pattern: `package_source` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal. This
keeps the behaviour of `package_source` explicit for every caller in the deps module.

Contains:
- `PackageSource` - the package source item
- `package_source` applies the same rule on every call, independent of call order

Immutability Contract: `package_source` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Equality Semantics: `package_source` hands out owned values or shared borrows only; no setter
mutates a stored value after construction, and two values with equal fields compare equal.

Validation Strategy: `package_source` performs no runtime validation of its own; the types of its
inputs already carry every invariant it needs, so invalid values cannot reach it.

Usage Examples: Call `package_source` from the deps services with already validated inputs and use
the result directly.

Domain Context: `package_source` gathers the package source items of the deps domain crate under one
path. `package_source` keeps each package source item in its own file so every item has one home.

Related Modules:
- `PackageSource` - the package source item

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod package_source;
