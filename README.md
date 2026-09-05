# beuvy

`beuvy` is a Vue-flavored declarative UI layer for Bevy. Write UI in a compact
SFC-like `.vue` format and materialize it with reusable controls from
`beuvy-runtime`.

- `beuvy` - declarative authoring: `<template>` parsing, directives such as
  `v-if`, `v-for`, `v-model`, `@click`, bindings, refs, and shell
  materialization on top of Bevy UI.
- `beuvy-runtime` - low-level Bevy UI kit: text, button, input, select, image,
  and link controls with utility-class styling and state-driven styles.

## Version Compatibility

| beuvy | bevy | MSRV |
| --- | --- | --- |
| 0.2 | 0.19 | 1.98 |

## Install

```toml
[dependencies]
beuvy = "0.2.0"
```

With explicit features:

```toml
[dependencies]
beuvy = { version = "0.2.0", default-features = false, features = ["vue"] }
```

Low-level runtime docs: [`beuvy-runtime/README.md`](./beuvy-runtime/README.md).

## Usage

Register both the runtime and declarative plugins. Published crates do not
bundle a default font, so insert `FontResource` with your own font asset before
`UiKitPlugin`, or set `--font-ui` to an asset path in your stylesheet.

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
cargo run --example declarative_vue
```

Date/time pickers live in `beuvy-components`; declarative `input type="date"` /
`type="time"` syntax is documented in
[`beuvy-components/README.md`](./beuvy-components/README.md) and shown in that
example.

## License

Licensed under the Apache License, Version 2.0.
