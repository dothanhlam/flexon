# Contributing to Flexon

Thank you for your interest in Flexon. This document explains how to contribute.

## Current Status

Flexon is in **early development**. We are still in the discovery and planning phase — no compiler exists yet. The best contributions right now are:

- Opening issues to discuss design decisions
- Exploring the [`as3_parser`](https://github.com/hydroper/as3parser) crate and reporting findings
- Reviewing the architecture documents
- Pointing out gaps or problems in the design

## Before You Start

- Read the [README](README.md) to understand what Flexon is
- Check [open issues](https://github.com/flexon-dev/flexon/issues) before opening a new one
- For large changes, open an issue to discuss first

## Development Setup

*Requirements will be documented as the project progresses. For now:*

- Rust **nightly**, pinned in `rust-toolchain.toml` (installed automatically by `rustup`). The AS3 parser crate needs nightly features, so stable cannot build the compiler
- Node.js 22 (see `.nvmrc`; run `nvm use`) — for `packages/`

## Code Guidelines

### Rust
- No `unsafe`, `unwrap`, `expect`, `panic`, `todo!`, `unreachable!`
- Run `cargo clippy` before committing
- Run `cargo test` before committing

### TypeScript
- Strict mode enabled
- Run `npm test` before committing

## Commit Messages

```
<type>: <short description>

Types: feat, fix, docs, refactor, test, chore
```

Examples:
```
feat(codegen): emit private fields as JS #private syntax
fix(parser): handle empty class body
docs: add MXML IoC wiring example to README
```

## Opening Issues

Use the issue templates. For bugs, include:
- What you expected
- What actually happened
- Minimal reproduction steps

## Pull Requests

- Keep PRs focused — one thing per PR
- Reference the related issue
- CI must pass

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](LICENSE).
