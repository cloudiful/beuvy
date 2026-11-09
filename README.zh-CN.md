# beuvy

[![crates.io](https://img.shields.io/crates/v/beuvy.svg)](https://crates.io/crates/beuvy)
[![docs.rs](https://img.shields.io/docsrs/beuvy)](https://docs.rs/beuvy)
[![license](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](./LICENSE)
[![bevy](https://img.shields.io/badge/bevy-0.20-blue.svg)](https://bevy.org)
[![MSRV](https://img.shields.io/badge/MSRV-1.98-blue.svg)](./Cargo.toml)

[English](README.md) | **简体中文**

`beuvy` 是面向 Bevy 的 Vue 风格声明式 UI 层。用紧凑的 SFC 式 `.vue` 格式编写
界面，并用 `beuvy-runtime` 的可复用控件实例化。游戏内不运行 Vue 运行时、DOM、
打包器或 HMR：SFC 只是编写语法，不是执行环境。

## 能力

| crate | 职责 |
| --- | --- |
| `beuvy` | 门面包：声明式编写能力加运行时重导出。 |
| `beuvy-declarative` | `.vue` 解析与指令（`v-if`、`v-for`、`v-model`、`@click`、绑定、ref）以及外壳实例化。 |
| `beuvy-runtime` | 底层 Bevy UI 套件：text、button、input、select、image、link 控件与工具类样式。 |
| `beuvy-components` | 日期/时间选择器及其他高阶控件。 |
| `beuvy-codegen` | 构建期为类型化 `.vue` 工作区生成 TypeScript。 |
| `beuvy-automation` | 语义化 UI 自动化，可选本地 BRP 调试面。 |

## 版本兼容

| beuvy | bevy | MSRV |
| --- | --- | --- |
| 0.7 | 0.20 | 1.98 |

## 安装

```toml
[dependencies]
beuvy = "0.7.0"
```

Feature：

- `runtime`、`declarative`（默认）
- `dsl`、`vue` — `declarative` 的别名
- `automation`（别名 `devtools`）— 可选开启的 UI 自动化面，默认关闭

```toml
[dependencies]
beuvy = { version = "0.7.0", default-features = false, features = ["runtime"] }
```

crate 文档：[`beuvy-runtime/README.md`](./beuvy-runtime/README.md)、
[`beuvy-components/README.md`](./beuvy-components/README.md)、
[`beuvy-codegen/README.md`](./beuvy-codegen/README.md)。

## 使用

注册运行时与声明式插件。已发布 crate 不内置字体，请在 `UiKitPlugin` 之前插入
`FontResource`，或在样式表中设置 `--font-ui` 指向字体资源路径。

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

以编程方式解析模板：

```rust
use beuvy::parse_declarative_ui_asset;

let asset = parse_declarative_ui_asset(
    r#"<template><button @click="tab = 'inventory'">Open</button></template>"#,
)?;
```

运行内置示例：

```bash
cargo run -p beuvy --example declarative_vue
```

运行原生视觉冒烟示例以查看演示页面：

```bash
cargo run -p beuvy --example visual_picker -- --scenario initial --artifact-dir target/visual-smoke/pr-initial --keep-artifacts
```

成功运行默认会删除截图与 manifest；`--keep-artifacts` 会把两者保留在
artifact 目录下以供审阅。

## 自动化（可选开启）

`automation` feature（别名 `devtools`）会加入仅限本机的 BRP/HTTP 调试面，供
测试、AI agent 与人工探查使用。交互是语义化的 —— 通过 `ref` / test id /
role / name 定位并执行白名单动作 —— 状态读取走结构化 snapshot，截图只作视觉
证据。该功能默认关闭，release 构建除非显式开启否则保持关闭。

```bash
cargo run -p beuvy --example automation_brp --features automation
```

示例在 `http://127.0.0.1:15702/` 提供 BRP（仅回环，没有 `0.0.0.0` 变体）。
语义方法为 `beuvy/ui/inspect`、`beuvy/ui/action`、`beuvy/ui/snapshot` 和
`beuvy/ui/screenshot`（后者的别名指向 `brp_extras/screenshot`，因此需要
`BrpExtrasPlugin`）。内置的任意 ECS 写入动词已被移除，客户端只能驱动白名单
语义动作。

```bash
curl -s -X POST http://127.0.0.1:15702/ \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"beuvy/ui/action","params":{"target":{"test_id":"language"},"action":"select","value":"zh"}}'
```

说明：响应默认不带 CORS 头，其他源的浏览器页面无法调用；仅当浏览器类工具需要
时才在 transport 插件上自行添加头。注册表每个 `Update` 刷新一次，因此请在帧
推进后再读取 snapshot。

MCP 属于外部适配器，绝不是游戏运行时依赖：另起一个进程，把这些回环 HTTP 调用
暴露为 MCP 工具（例如 `tools/` 下的 `rmcp` 薄封装），并让 `rmcp` 不进入
workspace members 与运行时依赖图。

## TypeScript UI 代码生成（可选开启）

`beuvy-codegen` 是工作流的构建期另一半：把游戏自有的 Rust schema 渲染为
`.vue` 工作区的 TypeScript 一侧。Bevy 运行时仍解析并实例化同一批 `.vue` 文件；
codegen 不运行 Vue 运行时、打包器或 HMR 服务器。

```bash
cargo run -p beuvy-codegen --bin beuvy-codegen -- init --ui-root ui --mode lite
```

用 `init` 脚手架，用 `beuvy_codegen::{UiSchema, UiActionSpec, UiPageSpec}` 描述
页面与动作，生成 `ui/src/generated/` 下的 TypeScript，编写页面后用
`cd ui && bun install && bun run typecheck` 做类型检查。`lite` 走本地 Vue shim
做类型检查；`full` 安装真实 `vue` 包。两种模式都只影响编写期检查。生成文件
职责、支持的 SFC 子集、`require-node.js` 预检原因与版本配对见
[`beuvy-codegen/README.md`](./beuvy-codegen/README.md)。

一个两页三动作的 fixture 位于
[`beuvy-codegen/examples/codegen_minimal/`](./beuvy-codegen/examples/codegen_minimal/)：运行
`cargo run -p beuvy-codegen --example codegen_minimal` 在临时目录构建，或加 `--write-fixture`
刷新仓库内输出。

## Range 输入

`<input type="range">` 是 Bevy UI slider，不是浏览器 DOM input。`min`、`max`、
`step`、绑定的 `:value`（或 `v-model`）以及 `@input` / `@change` 与其他 input
行为一致，并发出相同的 `InputValueChangedMessage`，既有处理逻辑无需改动。
`step` 会对取值吸附并夹取；拖动把当前指针位置映射到轨道几何，按住不放会持续
更新直到释放。

```html
<input type="range" name="volume" :value="ui.volume" min="0" max="100" step="5"
       @input="set_volume" />
```

日期/时间选择器与声明式 `input type="date"` / `type="time"` 语法见
[`beuvy-components/README.md`](./beuvy-components/README.md)。

## 发布

manifest 版本由 [`Cargo.toml`](./Cargo.toml) 的 workspace 统一继承。发布前
workspace 版本必须等于去掉前导 `v` 的 release tag（tag `vX.Y.Z` -> manifest
`X.Y.Z`）。`beuvy-codegen` 跟随 workspace 版本（`version.workspace = true`），配对关系见其 README。发布与打 tag 属于
另行明确授权的步骤。

## 许可证

Licensed under the Apache License, Version 2.0.
