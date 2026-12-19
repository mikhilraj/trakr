# Contributing to Trakr

Keep pull requests focused. Explain the change, add regression tests for fixes and update the documentation when behavior changes.

## Conventional Commits

Use `type(scope)!: subject`. The scope and breaking-change marker (`!`) are optional.
Choose `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore` or `revert`.
Start the subject with a lowercase imperative verb. Keep the whole header within 72 characters and omit the final period.
For example, `fix(api): reject empty requests`. Keep generation credits and round labels out of the message.

## Before opening a pull request

Run these commands from the repository root.

```sh
(cd contracts && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace)
(cd sdk && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace)
```
