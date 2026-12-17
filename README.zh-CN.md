# Beuvy

**用 Vue 风格模板或 React 风格 TSX 编写 Bevy 原生游戏界面。** 在 `.vue` 或 `.tsx` 里写布局，在 Rust 里管理游戏状态和处理操作，交给 Bevy UI 渲染。游戏中不需要浏览器、JavaScript 引擎、Vue 或 React。

[English](README.md) · Beuvy **0.8** · Bevy **0.20.1** · Rust **1.98+** · [Apache-2.0](LICENSE)

| [TSX · 装备背包](beuvy-facade/examples/declarative_react_page.tsx) | [Vue · 表单与日期选择器](beuvy-facade/examples/declarative_vue_page.vue) |
| --- | --- |
| ![原生背包界面：玩家名称和两个装备按钮](assets/tsx-inventory.png) | ![原生表单界面：展开的日历](assets/vue-controls.png) |

## 先跑起来

在仓库根目录任选一个示例运行：

```sh
cargo run -p beuvy --example declarative_react --no-default-features --features react,hot-reload
```

试试修改玩家名称或点击按钮装备物品。保持窗口打开，编辑 [GearButton.tsx](beuvy-facade/examples/GearButton.tsx)，保存后就能看到子组件热重载。

```sh
cargo run -p beuvy --example declarative_vue
```

切换中英文、选择日期和时间，或打开物品列表。两个示例都使用仓库 `assets/fonts/` 下的字体。

## 同一个操作，两种写法

下面两个按钮都会把物品名称传给同一个 Rust 动作。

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

**Rust**：加载界面前先注册动作。

```rust
use beuvy::{DeclarativeActionSpec, set_action_resolver};

set_action_resolver(|name| (name == "equip").then_some(DeclarativeActionSpec {
    action_id: "demo.equip",
    param_names: vec!["name"],
}));
```

[完整 Rust 示例](beuvy-facade/examples/declarative_react.rs) 展示了整个过程：用 `AssetServer` 加载页面，用 `LiveUi` 挂载，在 Bevy 系统中接收 `DeclarativeActionMessage`，再通过 `DeclarativeUiRuntimeValues` 更新界面。

## 接入游戏

在游戏项目的 `Cargo.toml` 中直接引用 GitHub 仓库。Cargo 会在 `Cargo.lock` 中记录具体的提交版本。

```toml
[dependencies]
bevy = "0.20.1"
beuvy = { git = "https://github.com/cloudiful/beuvy.git", tag = "v0.8.1", features = ["react"] }
```

| 需求 | Cargo 配置 |
| --- | --- |
| 只用 Vue 风格模板 | 保持默认配置 |
| Vue 和 TSX 混用 | 保留默认功能，增加 `react` |
| 只用 TSX | `default-features = false`，`features = ["react"]` |
| 只用 Rust 原生控件 | `default-features = false`，`features = ["runtime"]` |
| 开发时监听文件变化 | 增加 `hot-reload`，并用 `LiveUi` 挂载资源 |

在 `DefaultPlugins` 之后注册 `UiKitPlugin`、`PickerPlugin` 和 `DeclarativeUiPlugin::default()`。通过 `FontResource` 提供自己的字体，示例字体不会自动加载到游戏中。

**语法边界：** Beuvy 只解析受限的界面语法，不执行任意 JavaScript。支持数据绑定、条件渲染、带 key 的列表、原生控件和已注册的动作。TSX 支持类型化 Props，也可以通过 `AssetServer` 解析 `import { GearButton } from './GearButton.tsx'` 这样的本地具名导入。不支持 React Hooks，网络请求和游戏逻辑留在 Rust 中。列表使用稳定且唯一的 key，重排时可复用实体；模板热重载会重建挂载的子树，焦点可能重置。

[控件与样式](beuvy-runtime/README.md) · [日期与时间选择器](beuvy-components/README.md) · [TypeScript 类型生成](beuvy-codegen/README.md) · [可选 UI 自动化](beuvy-facade/examples/automation_brp.rs)
