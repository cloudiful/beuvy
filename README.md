# Beuvy

**Build native Bevy game UI with Vue-style templates or React-style TSX.** Write the layout in `.vue` or `.tsx`, keep game state and actions in Rust, and render with Bevy UI. No browser, JavaScript runtime, Vue or React required.

[简体中文](README.zh-CN.md) · Beuvy **0.8** · Bevy **0.20.1** · Rust **1.98+** · [Apache-2.0](LICENSE)

| [TSX · Inventory](beuvy-facade/examples/declarative_react_page.tsx) | [Vue · Controls and date picker](beuvy-facade/examples/declarative_vue_page.vue) |
| --- | --- |
| ![Native inventory with a player name and two equipment buttons](assets/tsx-inventory.png) | ![Native form with the calendar open](assets/vue-controls.png) |

## Run the examples

From the repository root, pick either example:

```sh
cargo run -p beuvy --example declarative_react --no-default-features --features react,hot-reload
```

Rename the player or equip an item. Edit [GearButton.tsx](beuvy-facade/examples/GearButton.tsx) while the window is open to see the imported component reload.

```sh
cargo run -p beuvy --example declarative_vue
```

Switch languages, try the date and time pickers, or open the inventory. Both examples use the font in `assets/fonts/`.

## One action, two syntaxes

Both buttons send the item name to the same Rust action:

**`GearButton.tsx`**

```tsx
export function GearButton(props: { name: string }) {
  return <button onClick={() => equip(props.name)}>Equip {props.name}</button>;
}
```

**`GearButton.vue`**

```vue
<template>
  <button @click="equip(props.name)">Equip {{ props.name }}</button>
</template>
```

**Rust** — register the action before loading the UI:

```rust
use beuvy::{DeclarativeActionSpec, set_action_resolver};

set_action_resolver(|name| (name == "equip").then_some(DeclarativeActionSpec {
    action_id: "demo.equip",
    param_names: vec!["name"],
}));
```

The [complete Rust example](beuvy-facade/examples/declarative_react.rs) loads a page with `AssetServer`, mounts it with `LiveUi`, and handles `DeclarativeActionMessage` in a Bevy system. The UI displays the result through `DeclarativeUiRuntimeValues`.

## Add to a game

Add Beuvy directly from GitHub in your game's `Cargo.toml`. Cargo records the exact commit in `Cargo.lock`.

```toml
[dependencies]
bevy = "0.20.1"
beuvy = { git = "https://github.com/cloudiful/beuvy.git", tag = "v0.8.1", features = ["react"] }
```

| What you need | Cargo features |
| --- | --- |
| Vue-style templates | Defaults |
| Vue and TSX together | Defaults + `react` |
| TSX only | `default-features = false`, `features = ["react"]` |
| Native Rust controls only | `default-features = false`, `features = ["runtime"]` |
| Watch files during development | Add `hot-reload` and mount assets with `LiveUi` |

Register `UiKitPlugin`, `PickerPlugin` and `DeclarativeUiPlugin::default()` after `DefaultPlugins`. Supply a font via `FontResource`; your game does not load the example font automatically.

**Syntax boundary:** Beuvy parses a restricted UI language, not arbitrary JavaScript. Use bindings, conditions, keyed lists, native controls and registered actions. TSX supports typed props and named imports such as `import { GearButton } from './GearButton.tsx'` through `AssetServer`. Keep hooks, network calls and gameplay logic out of templates. Use stable, unique keys to preserve rows across reorders. A template reload rebuilds the mounted subtree and can reset focus.

[Controls and styling](beuvy-runtime/README.md) · [Date and time pickers](beuvy-components/README.md) · [TypeScript codegen](beuvy-codegen/README.md) · [Optional UI automation](beuvy-facade/examples/automation_brp.rs)
