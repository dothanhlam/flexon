# parser-discovery

**Throwaway spike. Not part of the Flexon compiler.**

## Why this exists

The whole `as3c` compiler (Track A) and the MXML engine (Track C) sit on top of
an existing Rust AS3 parser crate. Before writing any codegen we need to know
what that parser can and cannot do, otherwise the plan may be built on
wrong assumptions. This is the "Discovery sprint" from the Flexon
Implementation Plan.

This spike answers:

1. Which crate do we depend on (`as3_parser` 1.0.25 vs `mxmlextrema-as3parser` 1.7.0)?
2. What do the AST nodes for the AS3 constructs we need look like?
3. What does the parser reject, and what is the workaround?
4. Does it parse MXML, or do we need our own `mxml-parser`?

Results are in [`NOTES.md`](NOTES.md). The real compiler crates should be
written from those notes, not by copying this code.

## What it does

`src/main.rs` parses one `.as` or `.mxml` file and prints the AST as JSON on
stdout. Parser diagnostics go to stderr as `DIAG: ...`.

```bash
cd spikes/parser-discovery
cargo run -q -- samples/01-class.as
cargo run -q -- samples/04-app.mxml
```

`samples/` has one file per group of questions (class/members, expressions,
extern, MXML).

## Requirements

Rust **nightly** (pinned by `rust-toolchain.toml`). The parser crate uses
`#![feature(decl_macro)]`, so stable cannot build it. This is a real
constraint for the whole project; see NOTES.md.

## Lifetime

Delete this directory once the findings have been moved into the real
workspace and the implementation plan. Keep `NOTES.md` somewhere permanent.
