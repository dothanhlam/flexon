# Discovery notes

Date: 2026-12-30. Parser: `mxmlextrema-as3parser` 1.7.0 (nightly Rust).
Samples in `samples/`; dump any AST with `cargo run -q -- <file>`.

## Decisions

- **Use `mxmlextrema-as3parser` 1.7.0, not `as3_parser`.** Same author and
  same codebase (hydroper); `as3_parser` is stuck at 1.0.25, the maintained
  line moved to the new name. 1.7.0 adds `apply_type_expression` and
  `node_assignment`, and drops `tree_semantics`.
- **Both crates parse all our samples without diagnostics.** `as3_parser`
  gives no reason to prefer it.
- **Toolchain must be nightly** (`#![feature(decl_macro, try_blocks)]`). Pin it
  with `rust-toolchain.toml` and set CI to nightly. Stable users cannot build
  `as3c` from source unless the parser is vendored or patched.
- **MXML is parsed by the same crate** (`ParserFacade::parse_mxml`), including
  `xmlns`, CDATA and processing instructions. `mxml-parser` may reduce to a
  thin layer on top. Also has a CSS parser (unused by us).
- The AST derives `Serialize`, so JSON dumps are free for debugging.

## API

```rust
let cu = CompilationUnit::new(Some(path), text);           // Rc<CompilationUnit>
let facade = ParserFacade(&cu, ParserOptions::default());
let program = facade.parse_program();                       // .as
let mxml = facade.parse_mxml();                             // .mxml
for d in cu.diagnostics() { d.format_english(); }           // errors, not panics
```

Parse errors are collected in `cu.diagnostics()`; a tree is still returned.

## The 8 questions

| # | Construct | AST |
|---|---|---|
| 1 | class | `ClassDefinition { attributes, name, type_parameters, extends_clause, implements_clause, block, asdoc }` |
| 2 | `private var _x:String` | `VariableDefinition { attributes:[Private], kind:Var\|Const, bindings:[{destructuring:{destructuring, type_annotation}, initializer}] }` |
| 3 | `package a.b {}` | `Program.packages: [PackageDefinition { name: [(id, loc)], block }]` |
| 4 | `import a.b.C` / `a.b.*` | `ImportDirective { package_name, import_specifier: Identifier(..) \| Wildcard }` |
| 5 | `x is Foo`, `x as Foo` | `Binary { operator: "Is" \| "As", left, right }` |
| 6 | `for each (var x in a)` | `ForInStatement { each: true, left, right, body }` (`for..in` has `each:false`) |
| 7 | `[Bindable]` | Yes: `Attribute::Metadata { name, entries }` in the `attributes` list of the following definition |
| 8 | `extern class` | **Not supported**, see below |

Other things seen:

- Modifiers (`public`, `static`, `override`) are all in `attributes`, in source order.
- Constructor: `FunctionDefinition.name = Constructor(..)`. Getter/setter: `Getter(..)` / `Setter(..)`.
- Parameters have `kind: Required | Rest` (`...rest` works), plus `default_value`.
- `Vector.<int>` is `WithTypeArguments { base, arguments }`, both in types and in `new`.
- `trace(x)` is a plain `Call` on identifier `trace`.
- **`uint(x)` / `int(x)` is also a plain `Call`**, indistinguishable from a function call at parse level.
  Codegen needs name resolution (or a builtin-type table) to turn it into `>>> 0`.
- MXML: `Element { name{prefix,name}, attributes[{xmlns,name,value}], content, closing_name }`,
  `CData`, `ProcessingInstruction`. Attribute values stay raw strings: `"{db}"` is **not** parsed
  as a binding expression, we must do that ourselves (can reuse `ParserFacade::parse_expression`).
- Source locations are `line:col-line:col` on every node (good for source maps and diagnostics).

## What the parser rejects, and workarounds

| Input | Result | Workaround |
|---|---|---|
| `public extern class A {}` | #1047 duplicate access modifier (`extern` read as namespace attr) | Do not use `extern` keyword. Use metadata, e.g. `[Extern]`, as the marker |
| bodyless `function f():void;` | #1055 must contain body | Use `native function f():void;` (accepted) |
| `native class` / `native var` / `[Extern]`+`native var` | #1049 unallowed attribute | Declare fields as `native function get x()` or keep to methods |

So the plan's "`extern class` → no code" must become something like
`[Extern] public class Foo { public native function bar():void; }`. Fields
need getter declarations. Needs a decision before Prompt 2.

## Open items (not yet checked)

- Type checker / name resolution: does the crate offer any, or is that all ours? (Looks like parser only.)
- E4X, `namespace`, `include`, `with`, regexp literals parse (nodes exist) but codegen policy is undecided.
- Error recovery quality on broken input (matters for the future LSP).
- Pseudocode codegen for a simple class: possible now, all needed fields exist (see table).
