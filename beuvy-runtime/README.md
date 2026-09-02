# beuvy-runtime

`beuvy-runtime` is a low-level UI kit for Bevy. It provides reusable controls
and utility-class styling used by the `beuvy` declarative layer.

- Core plugin `UiKitPlugin` with text, button, input, select, image, and link
  builders.
- Utility-class parsing via `parse_utility_classes`.

## Version Compatibility

| beuvy-runtime | bevy | MSRV |
| --- | --- | --- |
| 0.2 | 0.19 | 1.98 |

## Install

```toml
[dependencies]
bevy = "0.19.0"
beuvy-runtime = "0.2.0"
```

Via the facade crate:

```toml
[dependencies]
beuvy = { version = "0.2.0", default-features = false, features = ["runtime"] }
```

## Usage

Published crates do not ship a default font. Provide your own via
`FontResource` before `UiKitPlugin`, or set `--font-ui` in your stylesheet.

```rust
use bevy::prelude::*;
use beuvy_runtime::{AddButton, AddInput, AddText, UiKitPlugin};
use beuvy_runtime::text::FontResource;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(UiKitPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(FontResource::from_handle(
        asset_server.load("fonts/YourFont.ttf"),
    ));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(16.0)),
                row_gap: Val::Px(12.0),
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .with_children(|parent| {
            parent.spawn(AddText {
                text: "beuvy-runtime".to_string(),
                ..default()
            });
            parent.spawn(AddInput {
                name: "player_name".to_string(),
                placeholder: "Pilot name".to_string(),
                ..default()
            });
            parent.spawn(AddButton {
                name: "confirm".to_string(),
                text: "Launch".to_string(),
                ..default()
            });
        });
}
```

## License

Licensed under the Apache License, Version 2.0.
