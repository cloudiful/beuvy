# beuvy

[![crates.io](https://img.shields.io/crates/v/beuvy.svg)](https://crates.io/crates/beuvy)
[![docs.rs](https://img.shields.io/docsrs/beuvy)](https://docs.rs/beuvy)
[![license](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](./LICENSE)
[![bevy](https://img.shields.io/badge/bevy-0.20-blue.svg)](https://bevy.org)
[![MSRV](https://img.shields.io/badge/MSRV-1.98-blue.svg)](./Cargo.toml)

**English** | [简体中文](README.zh-CN.md)

`beuvy` is a Vue-flavored declarative UI layer for Bevy. Author UI in a compact
SFC-like `.vue` format and materialize it with reusable controls from
`beuvy-runtime`. No Vue runtime, DOM, bundler, or HMR runs inside the game: the
SFC is authoring syntax, not an execution environment.

## Capabilities

| Crate | Role |
| --- | --- |
| `beuvy` | Facade crate: declarative authoring plus runtime re-exports. |
| `beuvy-declarative` | `.vue` parsing and directives (`v-if`, `v-for`, `v-model`, `@click`, bindings, refs) plus shell materialization. |
| `beuvy-runtime` | Low-level Bevy UI kit: text, button, input, select, image, and link controls with utility-class styling. |
| `beuvy-components` | Date/time pickers and other higher-level controls. |
| `beuvy-codegen` | Build-time TypeScript generation for a typechecked `.vue` workspace. |
| `beuvy-automation` | Semantic UI automation with an optional localhost BRP surface. |

## Version Compatibility

| beuvy | bevy | MSRV |
| --- | --- | --- |
| 0.7 | 0.20 | 1.98 |

## Install

```toml
[dependencies]
beuvy = "0.7.0"
```

Features:

- `runtime`, `declarative` (default)
- `dsl`, `vue` — aliases for `declarative`
- `automation` (alias `devtools`) — opt-in UI automation surface, off by default

```toml
[dependencies]
beuvy = { version = "0.7.0", default-features = false, features = ["runtime"] }
```

Crate docs: [`beuvy-runtime/README.md`](./beuvy-runtime/README.md),
[`beuvy-components/README.md`](./beuvy-components/README.md),
[`beuvy-codegen/README.md`](./beuvy-codegen/README.md).

## Usage

Register the runtime and declarative plugins. Published crates do not bundle a
font, so insert `FontResource` before `UiKitPlugin`, or set `--font-ui` to an
asset path in your stylesheet.

```rust
use bevy::prelude::*;
use beuvy::{DeclarativeUiPlugin, FontResource, UiKitPlugin};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(UiKitPlugin)
        .add_plugins(DeclarativeUiPlugin::default())
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(FontResource::from_handle(
        asset_server.load("fonts/YourFont.ttf"),
    ));
}
```

Parse a template programmatically:

```rust
use beuvy::parse_declarative_ui_asset;

let asset = parse_declarative_ui_asset(
    r#"<template><button @click="tab = 'inventory'">Open</button></template>"#,
)?;
```

Run the included example:

```bash
cargo run -p beuvy --example declarative_vue
```

Run the native visual smoke runner to review the demo page:

```bash
cargo run -p beuvy --example visual_picker -- --scenario initial --artifact-dir target/visual-smoke/pr-initial --keep-artifacts
```

A successful run removes its screenshot and manifest by default; `--keep-artifacts`
retains both under the artifact directory for review.

## Automation (opt-in)

The `automation` feature (alias `devtools`) adds a localhost-only BRP/HTTP debug
surface for tests, AI agents, and manual poking. Interaction is semantic —
`ref` / test-id / role / name selectors and whitelisted actions — while state
reads go through structured snapshots and screenshots stay visual evidence. It
is disabled by default and stays off in release builds unless enabled.

```bash
cargo run -p beuvy --example automation_brp --features automation
```

The example serves BRP at `http://127.0.0.1:15702/` (loopback only; there is no
`0.0.0.0` variant). The semantic methods are `beuvy/ui/inspect`,
`beuvy/ui/action`, `beuvy/ui/snapshot`, and `beuvy/ui/screenshot` (an alias of
`brp_extras/screenshot`, which requires `BrpExtrasPlugin`). Built-in BRP verbs
that write arbitrary ECS state are removed, so a client can only drive the
whitelisted semantic actions.

```bash
curl -s -X POST http://127.0.0.1:15702/ \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"beuvy/ui/action","params":{"target":{"test_id":"language"},"action":"select","value":"zh"}}'
```

Notes: the response has no CORS headers by default, so a browser page on another
origin cannot call it — add headers on the transport plugin only if a
browser-based tool needs them. The registry refreshes each `Update`, so read
snapshots after a frame has ticked.

MCP is an external adapter, never a game dependency: run a separate process that
exposes these loopback HTTP calls as MCP tools (for example a thin `rmcp` server
under `tools/`), and keep `rmcp` out of the workspace members and runtime
dependency graph.

## TypeScript UI codegen (opt-in)

`beuvy-codegen` is the build-time half of the workflow: it renders a game-owned
Rust schema into the TypeScript side of a `.vue` workspace. The Bevy runtime
still parses and materializes the same `.vue` files; codegen never runs a Vue
runtime, bundler, or HMR server.

```bash
cargo run -p beuvy-codegen --bin beuvy-codegen -- init --ui-root ui --mode lite
```

Scaffold with `init`, describe pages and actions with `beuvy_codegen::{
UiSchema, UiActionSpec, UiPageSpec }`, generate the TypeScript under
`ui/src/generated/`, write the pages, then typecheck with
`cd ui && bun install && bun run typecheck`. `lite` typechecks against a local
Vue shim; `full` installs the real `vue` package. Both modes only affect
author-time checking. See [`beuvy-codegen/README.md`](./beuvy-codegen/README.md)
for the generated file responsibilities, the supported SFC subset, the
`require-node.js` preflight rationale, and the version pairing.

A two-page, three-action fixture lives in
[`beuvy-codegen/examples/codegen_minimal/`](./beuvy-codegen/examples/codegen_minimal/): run
`cargo run -p beuvy-codegen --example codegen_minimal` for a temp build, or add `--write-fixture`
to refresh the checked-in output.

## Range inputs

`<input type="range">` is a Bevy UI slider, not a browser DOM input. `min`,
`max`, `step`, a bound `:value` (or `v-model`), and `@input` / `@change` behave
like other inputs and emit the same `InputValueChangedMessage`, so existing
handlers keep working. `step` snaps and clamps the value; drag maps the current
pointer position through the track and keeps updating until release.

```html
<input type="range" name="volume" :value="ui.volume" min="0" max="100" step="5"
       @input="set_volume" />
```

Date/time pickers and declarative `input type="date"` / `type="time"` syntax are
documented in [`beuvy-components/README.md`](./beuvy-components/README.md).

## Release

Manifest versions are workspace-inherited in [`Cargo.toml`](./Cargo.toml). Before
publishing, the workspace version must equal the release tag without its leading
`v` (tag `vX.Y.Z` -> manifest `X.Y.Z`). `beuvy-codegen` tracks the workspace version
(`version.workspace = true`); see its README for the pairing. Publishing and tagging are a
separate, explicitly authorized step.

## License

Licensed under the Apache License, Version 2.0.
