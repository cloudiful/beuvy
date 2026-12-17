# beuvy-codegen

`beuvy-codegen` turns a game-owned Rust UI schema into the TypeScript side of a
Beuvy `.vue` or `.tsx` workspace. It is a build-time library plus a small `init` CLI; the
Bevy runtime never depends on it and it carries no game concepts.

- `beuvy-codegen` - `UiSchema` -> generated `package.json`, `tsconfig.json`,
  action helpers, and page-prop interfaces.
- `beuvy` / `beuvy-runtime` - parse and materialize the `.vue` or `.tsx` pages at
  runtime.

## Version compatibility

`beuvy-codegen` tracks the workspace version (`version.workspace = true`,
currently `0.8.1`) and never links into the runtime dependency graph.

| Beuvy runtime (git tag) | beuvy-codegen | TypeScript toolchain |
| --- | --- | --- |
| v0.8.x | 0.8.x (workspace) | vue/compiler-sfc `^3.5.42`, postcss `^8.5.28`, tailwindcss `^4.3.3`, typescript `^6.0.3`, vue-tsc `^3.3.11` |

The toolchain versions above are pinned in the generated `package.json`.

## Scaffold a workspace

The CLI writes a game-independent skeleton. It never overwrites existing
`.vue` or style sources, so it is safe to re-run.

```bash
cargo run -p beuvy-codegen --bin beuvy-codegen -- init --ui-root ui --mode lite
```

- `--ui-root <relative-path>` is required and must stay inside the repository.
- `--mode <lite|full|tsx>` defaults to `lite`. `tsx` emits JSX declarations for native controls, bindings and Rust actions. Use `tsc` for type checking; the Bevy loader enforces the restricted syntax and resolves relative `.tsx` component imports.
- Absolute paths, `..` traversal, and `node_modules` roots exit non-zero with a
  readable error.

## Game workflow

```text
cargo add beuvy beuvy-codegen
beuvy-codegen init --ui-root ui --mode lite
define the Rust UiSchema
generate the TypeScript actions and page props
write the restricted Vue SFCs
bun run typecheck
start the Bevy game; the resolver dispatches actions
```

In Rust:

```rust
use beuvy_codegen::{generate, write_files, GeneratorConfig, UiSchema};

let schema: UiSchema = my_game_schema();
let files = generate(&schema, &config)?;
write_files(repo_root, &files)?;
```

`generate` only builds files in memory; `write_files` is the only writer. Both
reject empty, absolute, `..`, and `node_modules` paths, and re-running
generation over the same input is byte-identical.

Then ship the matching `.vue` page and keep the runtime resolvers in the game:

```rust
use beuvy::{DeclarativeActionSpec, set_action_resolver, set_ref_resolver};

set_action_resolver(|name| match name {
    "demoRefresh" => Some(DeclarativeActionSpec { action_id: "demo.refresh", param_names: vec![] }),
    _ => None,
});
set_ref_resolver(|_commands, _entity, _ref_id| {});
```

`set_action_resolver` and `set_ref_resolver` are always provided by the game;
`beuvy-codegen` only emits the TypeScript types and helper functions that make
the page calls typecheck and dispatch. A complete two-page, three-action
walkthrough lives in [`examples/codegen_minimal.rs`](examples/codegen_minimal.rs),
with its checked-in generated workspace under
[`examples/codegen_minimal/`](examples/codegen_minimal/).

Run the example to build a throwaway workspace under the system temp directory,
or add `--write-fixture` to refresh the checked-in fixture instead:

```bash
cargo run -p beuvy-codegen --example codegen_minimal
cargo run -p beuvy-codegen --example codegen_minimal -- --write-fixture
```

The `--write-fixture` form is shell-independent (Bash, PowerShell, `cmd`), and
`BEUVY_CODEGEN_WRITE_FIXTURE=1` remains a compatible opt-in for the same
refresh. A plain run never writes to the checked-in fixture.

## Modes

| mode | `vue` resolution | use |
| --- | --- | --- |
| `lite` (default) | local `src/shims/vue-lite.ts` shim | typecheck without installing Vue |
| `full` | real `vue` dependency in `package.json` | editor and ecosystem compatibility |
| `tsx` | no Vue or React dependency | strict TypeScript with ambient JSX types and no emitted JavaScript |

Both Vue modes produce the same Bevy-facing behavior; the runtime only ever reads
the `.vue` source. `generate` marks the lite shim as a stale generated file in
`full` mode, so `write_files` deletes `src/shims/vue-lite.ts` after a mode
switch. Cleanup only removes explicit known-generated paths: it never scans or
clears a directory, so hand-written files under the generated tree survive.

## Generated file responsibilities

| path | responsibility |
| --- | --- |
| `package.json` | pinned toolchain, `generate:ui` / `typecheck` scripts |
| `scripts/require-node.js` | Bun-run preflight; fails `typecheck` non-zero when a real `node` is missing |
| `tsconfig.json` | strict config, `@/*` -> `./src/*`, no `baseUrl` |
| `src/env.d.ts` | `.vue` module and Beuvy host global declarations |
| `src/index.ts` | barrel re-exporting the generated directories |
| `src/shims/vue-lite.ts` | `lite`-only `vue` shim (`computed`, `defineProps`); removed on a `full` write |
| `src/generated/ui-actions/**` | action-id union, per-domain helper functions, host globals, barrel |
| `src/generated/page-props/**` | one named interface per page plus barrel |
| `styles.css` | generated stylesheet, emitted only when `styles/theme.css` or a plain `<style>` block exists |

Never edit generated files by hand; edit the Rust schema or the style sources
and regenerate. Page routing, asset mapping, action dispatch, and runtime
validation stay in the game.

Arbitrary layout lengths in generated styles accept `px`, `%`, `vw`, `vh`, `em`,
and `rem`; text size, line height, and border width remain `px`-only.

## Supported `.vue` subset

Beuvy is a restricted Vue SFC subset, not a Vue runtime. The parser accepts:

- exactly one top-level `<template>` with exactly one root element;
- at most one optional `<script setup>` (or legacy `<script>`) block;
- optional plain `<style>` blocks (no `scoped`, `module`, or other attributes);
- directives `v-if` / `v-else`, `v-for`, `v-model`, `v-show`, `@click` /
  `@input` / `@change` / `@scroll` / `@wheel`, and `:attr` bindings;
- script contents limited to imports, `type` / `interface` declarations,
  `defineProps<T>()`, literal `let` / `const` state, and `const` computed
  locals.

Runtime functions, arbitrary component imports, custom components, slots, and
full Vue reactivity are out of scope.

## vue-tsc scope

`vue-tsc` runs **only for editor support and `typecheck`**. It validates the
generated types against the `.vue` sources; it does not execute the UI. Bevy
materializes the same page through `beuvy`'s parser and runtime.

```bash
bun install && bun run typecheck   # inside the generated ui_root
```

The generated `typecheck` script runs
`bun ./scripts/require-node.js && node ./node_modules/vue-tsc/bin/vue-tsc.js -p tsconfig.json --noEmit`.
`vue-tsc` installs its Vue SFC support by intercepting Node's `fs.readFileSync`,
and Bun's runtime bypasses that hook: running `vue-tsc` under Bun silently skips
every `.vue` file and reports success even for real type errors. When `node` is
missing, Bun's script runner also injects its own `node` shim, so the `node`
invocation alone still exits 0. The generated `scripts/require-node.js` preflight
runs under Bun, resolves the candidate binary, and verifies it is real Node
rather than Bun's shim; it exits non-zero with a readable error otherwise. Node
must be on `PATH` (the repository manages it with `mise`), and a missing runtime
is a visible failure instead of a false pass.

There is no Vue runtime inside the game and no bundler or HMR step; `bun run
typecheck` is the author-time check.

## License

Licensed under the Apache License, Version 2.0.
