# Flexon

> Open-source low-code platform for Node.js — declare components in MXML, write logic in ActionScript 3, compile to JavaScript.

Flexon brings back the **application architecture of Adobe Flex** — without the UI layer. Write typed, declarative Node.js applications using MXML for component wiring and ActionScript 3 for logic.

```xml
<!-- app.mxml -->
<app:Application xmlns:app="flexon.app"
                 xmlns:db="flexon.db"
                 xmlns:http="flexon.http"
                 xmlns:svc="com.example">

    <fx:Declarations>
        <db:PostgresPool id="db"      url="{Env.DATABASE_URL}"/>
        <svc:UserService id="userSvc" db="{db}"/>
    </fx:Declarations>

    <http:Server port="{Env.PORT}">
        <http:Route path="/users" method="GET" handler="{userSvc.getAll}"/>
    </http:Server>

</app:Application>
```

```bash
as3c app.mxml --out dist/
node dist/app.js
# → Server running on port 3000
```

## What is Flexon?

Flexon is a compiler and runtime for building Node.js applications declaratively. It consists of:

- **`as3c`** — compiler that transpiles ActionScript 3 (`.as`) and MXML (`.mxml`) to ESM JavaScript
- **`@flexon/*`** — runtime npm packages: event system, data binding, HTTP services, state machine
- **VS Code extension** — syntax highlighting, build integration, and graph visualization *(planned)*

MXML is not just markup — it is a **declaration graph** that can be compiled to code *or* rendered as a visual node editor, enabling both code-first and low-code workflows on the same file.

## Why ActionScript 3 and MXML?

ActionScript 3 predates TypeScript and introduced strong typing, true private members, and class-based OOP to web development. MXML's declarative dependency injection predates Spring XML, Angular, and NestJS modules.

Both languages died with Flash — not because the ideas were bad, but because the runtime was. Flexon separates the language from the runtime.

## Status

> ⚠️ **Early development.** Nothing works yet. We are in the discovery and planning phase.

See [Implementation Plan](docs/) for the roadmap.

## Roadmap

| Milestone | Description | Status |
|---|---|---|
| M0 Discovery | Explore `as3_parser` crate, document AST | 🔲 |
| M1 as3c compiles | `as3c HelloWorld.as` → runnable JS | 🔲 |
| M2 TM Grammar | Syntax highlighting in VS Code | 🔲 |
| M3 Hello World | HTTP server from AS3 source | 🔲 |
| M4 VS Code build | Build/Run commands in VS Code | 🔲 |
| M5 MXML server | HTTP server declared entirely in MXML | 🔲 |
| M6 Graph view | MXML dependency graph in VS Code | 🔲 |

## Project Structure

```
flexon/
├── crates/
│   ├── as3c-parser/        AS3 parser (wraps hydroper/as3_parser)
│   ├── as3c-typechecker/   Type inference and error reporting
│   ├── as3c-codegen/       AS3 AST → ESM JavaScript
│   ├── as3c-dts/           .d.ts generation for TypeScript interop
│   ├── mxml-parser/        XML → MXML AST
│   ├── mxml-codegen/       MXML AST → JavaScript IoC wiring
│   ├── mxml-graph/         MXML AST → JSON graph (for visual editor)
│   └── as3c-cli/           Binary entry point
└── packages/
    ├── @flexon/runtime     Vector, Dictionary, trace
    ├── @flexon/core        IEventDispatcher, EventDispatcher
    ├── @flexon/binding     [Bindable], ChangeWatcher
    ├── @flexon/collections ArrayCollection
    ├── @flexon/services    HTTPService, HttpServer
    └── @flexon/states      State machine
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

This project is in early development. The best way to contribute right now is to open an issue to discuss ideas, or join the discovery of the [`as3_parser`](https://github.com/hydroper/as3parser) crate API.

## License

MIT — see [LICENSE](LICENSE).
