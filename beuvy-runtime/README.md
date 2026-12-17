# beuvy-runtime

`beuvy-runtime` is a low-level UI kit for Bevy. It provides reusable controls
and utility-class styling used by the `beuvy` declarative layer.

- Core plugin `UiKitPlugin` with text, button, input, select, image, and link
  builders.
- Low-level popup placement contract `PopupPanel`/`PopupPlugin` shared by
  floating panels such as select.
- Utility-class parsing via `parse_utility_classes`.

## Utility lengths

Layout utilities accept arbitrary `px`, `%`, `vw`, `vh`, `em`, and `rem` values,
for example `w-[10em]`, `p-[1.25rem]`, `gap-[1em]`, `left-[2rem]`, and
`rounded-[0.5rem]`. `em`/`rem` pass through as native `Val::Em`/`Val::Rem` and
resolve against the node and root font sizes at layout time. Text size, line
height, and border width accept `px` only, so `text-[1rem]`, `leading-[1rem]`,
and `border-[1rem]` are rejected.

## Popup placement contract

`PopupPanel` binds a floating panel to an anchor entity and `PopupPlugin`
registers the shared `sync_popup_panel_placement` system. The contract only
positions visible `Node`s inside the nearest clipping ancestor or window
(above/below flip, clamped position, anchor width, max height, vertical
scroll). Open state, `Node.display`, outside-click close, focus trap, and
keyboard navigation stay with the owning composite control.

```rust
use bevy::prelude::*;
use beuvy_runtime::{PopupPanel, PopupPlugin};

fn spawn_popup(commands: &mut Commands, anchor: Entity) -> Entity {
    commands.spawn((
        PopupPanel::new(anchor),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            ..default()
        },
    )).id()
}
```

## Version Compatibility

| beuvy-runtime | bevy | MSRV |
| --- | --- | --- |
| 0.8 | 0.20 | 1.98 |

## Install

```toml
[dependencies]
bevy = "0.20.1"
beuvy-runtime = { git = "https://github.com/cloudiful/beuvy.git", rev = "d04ea40462519fb0cb5f7ecfa1e0a3e046497e0e" }
```

Via the facade crate:

```toml
[dependencies]
beuvy = { git = "https://github.com/cloudiful/beuvy.git", rev = "d04ea40462519fb0cb5f7ecfa1e0a3e046497e0e", default-features = false, features = ["runtime"] }
```

## Usage

Beuvy does not load a default font. Provide your own via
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
