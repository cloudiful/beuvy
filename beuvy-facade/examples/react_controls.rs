#[allow(dead_code)]
mod support;

use beuvy::{
    DeclarativeActionMessage, DeclarativeActionSpec, DeclarativeEventData, DeclarativeUiAsset,
    DeclarativeUiRuntimeValues, parse_react_ui_asset, set_action_resolver,
};
use bevy::prelude::*;

fn page_asset() -> DeclarativeUiAsset {
    parse_react_ui_asset(include_str!("react_controls.tsx")).expect("controls should parse")
}

fn main() {
    let mut app = App::new();
    support::add_demo_plugins(&mut app, "Beuvy TSX controls");
    support::add_demo_systems(&mut app, page_asset);
    install_controls(&mut app);
    app.run();
}

fn install_controls(app: &mut App) {
    set_action_resolver(|name| {
        let action_id = match name {
            "switchLanguage" => "language",
            "overview" => "overview",
            "inventory" => "inventory",
            "ready" => "ready",
            "busy" => "busy",
            "search" => "ui.search",
            "chooseDate" => "ui.trip_date",
            "chooseTime" => "ui.trip_time",
            _ => return None,
        };
        Some(DeclarativeActionSpec {
            action_id,
            param_names: vec![],
        })
    });
    app.add_systems(Startup, |mut values: ResMut<DeclarativeUiRuntimeValues>| {
        set_language(&mut values, false);
        values.set("ui.inventory", false);
        values.set("ui.overview", true);
    })
    .add_systems(PostUpdate, handle_controls);
}

fn set_language(values: &mut DeclarativeUiRuntimeValues, chinese: bool) {
    for (key, en, zh) in [
        ("date", "Departure date", "出发日期"),
        ("time", "Departure time", "出发时间"),
        ("returnDate", "Return date · locked", "返程日期 · 已锁定"),
        (
            "subtitle",
            "TSX templates, Rust props and action dispatch",
            "TSX 模板、Rust 属性与动作分发",
        ),
        ("status", "Status", "运行状态"),
        ("language", "中文", "English"),
        ("overview", "Table", "表格"),
        ("inventory", "List", "列表"),
        ("ready", "Set Ready", "设为就绪"),
        ("busy", "Set Busy", "设为忙碌"),
        ("schedule", "Trip schedule", "行程安排"),
        ("selected", "Selected", "已选"),
        ("items", "Inventory", "库存"),
        ("number", "No.", "序号"),
        ("name", "Item", "物品"),
        ("count", "Count", "数量"),
        ("action", "Action", "操作"),
        ("total", "Total", "总计"),
    ] {
        values.set(format!("labels.{key}"), if chinese { zh } else { en });
    }
}

fn handle_controls(
    mut actions: MessageReader<DeclarativeActionMessage>,
    mut values: ResMut<DeclarativeUiRuntimeValues>,
    mut chinese: Local<bool>,
) {
    for action in actions.read() {
        match (action.action_id.as_str(), &action.event_data) {
            ("language", _) => {
                *chinese = !*chinese;
                set_language(&mut values, *chinese);
            }
            (tab @ ("inventory" | "overview"), _) => {
                values.set("ui.inventory", tab == "inventory");
                values.set("ui.overview", tab == "overview");
            }
            ("ready", _) => values.set("ui.status", if *chinese { "就绪" } else { "Ready" }),
            ("busy", _) => values.set("ui.status", if *chinese { "忙碌" } else { "Busy" }),
            ("ui.search", DeclarativeEventData::Input { value, .. })
            | ("ui.trip_date" | "ui.trip_time", DeclarativeEventData::Change { value }) => {
                values.set(&action.action_id, value.clone());
            }
            _ => {}
        }
    }
}
