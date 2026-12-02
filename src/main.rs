// SPDX-License-Identifier: GPL-3.0-or-later
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::{Path, PathBuf},
};
use xr_component_ipc::{Client, SeqPacket};
use xr_spatial_kit::{Action, InteractionState, Kind, Phase, PointerEvent, Scene, Widget};

const TABS: [&str; 4] = ["天象", "伴生体", "设备", "隐私"];
const PRESETS: [(&str, &str); 5] = [
    ("qingkong", "晴空"),
    ("liuxia", "流霞"),
    ("xingye", "星野"),
    ("lingtou", "灵透"),
    ("jingtou", "镜透"),
];
const SKINS: [(&str, &str); 4] = [
    ("optical_crystal_core", "澄光晶核"),
    ("origami_sky_bird", "折纸晶鸟"),
    ("porcelain_spirit", "瓷釉小宠"),
    ("light_only", "纯光影"),
];
const CONTROLS: [(&str, &str); 6] = [
    ("wifi", "无线网络"),
    ("bluetooth", "蓝牙"),
    ("mute", "音频静音"),
    ("power_saver", "节能模式"),
    ("passthrough", "实景透视"),
    ("double_tap", "双敲透视"),
];
const PANEL: &str = "settings-panel";

fn request(socket: &Path, action: &str, value: Value) -> Result<Value> {
    let peer = SeqPacket::connect(socket)?;
    peer.send(&json!({"action":action,"value":value}), &[])?;
    let packet = peer.recv(35000)?.context("settings broker timed out")?;
    ensure!(
        packet.fds.is_empty() && packet.message["ok"] == true,
        "settings request rejected"
    );
    Ok(packet.message["result"].clone())
}

fn rows(state: &Value, tab: usize) -> Vec<(String, String)> {
    let mut items = Vec::new();
    let mut row = |title: String, action: String| items.push((title, action));
    let current = |key: &str, value: &str| if state[key] == value { "  •" } else { "" };
    match tab {
        0 => {
            for (id, name) in PRESETS {
                if state["presets"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|v| v == id))
                {
                    row(
                        format!("{name}{}", current("active_theme", id)),
                        format!("preset:{id}"),
                    );
                }
            }
            if !state["active_theme"].is_null() {
                row("保存当前天象".into(), "save".into());
            }
            for id in state["saved"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                row(format!("已保存 · {id}"), format!("restore:{id}"));
            }
        }
        1 => {
            for (id, name) in SKINS {
                row(
                    format!("{name}{}", current("skin", id)),
                    format!("skin:{id}"),
                );
            }
            if let Some(value) = state["fullscreen_convergence"].as_bool() {
                row(
                    format!("全屏观影收敛 · {}", on(value)),
                    format!("convergence:{}", !value),
                );
            }
        }
        2 => {
            if let Some(volume) = state["levels"]["volume"].as_u64() {
                row(format!("扬声器音量 · {volume}%"), "volume".into());
            }
            for (id, name) in CONTROLS {
                if let Some(value) = state["controls"][id].as_bool() {
                    row(
                        format!("{name} · {}", on(value)),
                        format!("{id}:{}", !value),
                    );
                }
            }
            if let Some(fov) = state["horizontal_fov_deg"].as_f64() {
                row(format!("光学水平视场 · {fov:.1}°"), String::new());
            }
            if items.is_empty() {
                items.push(("当前会话未提供设备控制".into(), String::new()));
            }
        }
        _ => {
            if let Some(value) = state["snapshot_access"].as_bool() {
                row(
                    format!("受保护窗口快照 · {}", on(value)),
                    format!("snapshot_access:{}", !value),
                );
            }
            row("每次快照均需手柄确认".into(), String::new());
            for entry in state["snapshot_events"]
                .as_array()
                .into_iter()
                .flatten()
                .rev()
            {
                let outcome = match entry[1].as_str() {
                    Some("approved") => "用户已批准",
                    Some("requested") => "等待确认",
                    Some("cancelled") => "已取消",
                    Some("delivered") => "已交付只读快照",
                    Some("disconnected") => "请求者已退出",
                    Some("physical_controller_unavailable") => "未连接物理手柄",
                    _ => continue,
                };
                row(format!("#{}  {outcome}", entry[0]), String::new());
            }
        }
    }
    items
}

fn on(value: bool) -> &'static str {
    if value { "开" } else { "关" }
}

fn scene(state: &Value, tab: usize, page: usize, message: &str) -> Scene {
    let items = rows(state, tab);
    let row_count = items.len().saturating_sub(page * 5).min(5);
    let footer = 126. + row_count as f32 * 55.;
    let height = footer + if page > 0 || items.len() > (page + 1) * 5 || !message.is_empty() { 58. } else { 6. };
    let size = [0.7, height * 0.7 / 560.];
    let mut scene = Scene::new([560., height], size, [0., 1.55, -1.2], "world_locked");
    scene.push(Widget::horizon_panel(
        PANEL,
        [560., height],
        size,
        -19.,
        9.,
        1.2,
    ));
    scene.push(Widget::card("background", [0., 0., 560., height], "panel.background").parent(PANEL));
    scene.push(
        Widget::text("title", [20., 10., 430., 44.], "空间设置", "text.primary").parent(PANEL),
    );
    scene.push(
        Widget::button(
            "close",
            [464., 8., 76., 48.],
            "关闭",
            "close",
            "button.secondary",
        )
        .parent(PANEL),
    );
    for (index, label) in TABS.iter().enumerate() {
        scene.push(
            Widget::button(
                &format!("tab-{index}"),
                [20. + index as f32 * 132., 66., 124., 48.],
                label,
                &format!("tab:{index}"),
                if index == tab {
                    "button.primary"
                } else {
                    "button.secondary"
                },
            )
            .parent(PANEL),
        );
    }
    for (index, (label, action)) in items.iter().skip(page * 5).take(5).enumerate() {
        let rect = [20., 126. + index as f32 * 55., 520., 48.];
        let id = format!("item-{index}");
        if action == "volume" {
            scene.push(Widget::text("volume-label", [rect[0], rect[1], 200., rect[3]], label, "text.primary").parent(PANEL));
            scene.push(Widget::slider(&id, [228., rect[1], 304., rect[3]], state["levels"]["volume"].as_f64().unwrap_or(0.) as f32, 0., 100., action, "slider.primary").parent(PANEL));
            continue;
        }
        scene.push(
            if action.is_empty() {
                Widget::text(&id, rect, label, "text.secondary")
            } else {
                Widget::button(&id, rect, label, action, if label.ends_with("  •") { "button.primary" } else { "button.secondary" })
            }
            .parent(PANEL),
        );
        if let Some(preset) = action.strip_prefix("preset:") {
            scene.push(Widget::icon(&format!("cover-{index}"),
                [450., rect[1] + 5., 68., 38.], &format!("aether.{preset}"), "agent.cover").parent(PANEL));
        }

    }
    if page > 0 {
        scene.push(
            Widget::button(
                "back",
                [20., footer, 100., 48.],
                "上一页",
                "back",
                "button.secondary",
            )
            .parent(PANEL),
        );
    }
    if items.len() > (page + 1) * 5 {
        scene.push(
            Widget::button(
                "next",
                [440., footer, 100., 48.],
                "下一页",
                "next",
                "button.secondary",
            )
            .parent(PANEL),
        );
    }
    if !message.is_empty() {
    scene.push(
        Widget::text(
            "message",
            [140., footer, 280., 48.],
            message,
            "text.secondary",
        )
        .parent(PANEL),
    );
    }
    scene
}

fn activate(socket: &Path, action: &str) -> Result<()> {
    let (name, arg) = action.split_once(':').unwrap_or((action, ""));
    let value = match arg {
        "" => Value::Null,
        "true" => true.into(),
        "false" => false.into(),
        _ => arg.into(),
    };
    request(socket, name, value)?;
    Ok(())
}

fn main() -> Result<()> {
    let runtime =
        PathBuf::from(env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR required")?);
    let mut desktop = runtime.join("xr-desktop/shell.sock");
    let mut broker = runtime.join("xr-settings/control.sock");
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--wm" {
            desktop = args.next().context("WM socket required")?.into();
        } else if arg == "--settings" {
            broker = args.next().context("broker socket required")?.into();
        } else {
            bail!("usage: xr-settings [--wm SOCKET] [--settings SOCKET]");
        }
    }
    let mut client = Client::connect_capabilities(
        &desktop,
        "xr-settings",
        xr_protocols::Role::SpatialApplet,
        &[
            "core.v1",
            "scene.v1",
            "scene.horizon-spawn.v1",
            "scene.spatial-policy.v1",
            "scene.spherical-placement.v1",
            "input.v1",
        ],
        &[],
    )?;
    let mut state = request(&broker, "state", Value::Null)?;
    let mut revision = 0u64;
    let (mut tab, mut page) = (0usize, 0usize);
    let mut widgets = BTreeMap::<String, Widget>::new();
    let mut states = BTreeMap::<String, InteractionState>::new();
    let mut nodes = BTreeSet::<String>::new();
    let (mut dirty, mut pending) = (true, false);
    let mut message = "";
    loop {
        if dirty && !pending {
            let model = scene(&state, tab, page, message);
            let new_nodes: BTreeSet<_> = model.widgets.iter().map(|w| w.id.clone()).collect();
            let mut operations = model.operations();
            for old in nodes.difference(&new_nodes) {
                operations.push(json!({"op":"remove_node","node_id":old}));
            }
            client.send("SceneTransaction",json!({"base_revision":revision.to_string(),"revision":(revision+1).to_string(),"operations":operations}),&[])?;
            widgets = model
                .widgets
                .into_iter()
                .map(|w| (w.id.clone(), w))
                .collect();
            nodes = new_nodes;
            states.clear();
            dirty = false;
            pending = true;
        }
        let Some(packet) = client.recv(-1)? else {
            continue;
        };
        ensure!(packet.fds.is_empty(), "unexpected descriptor");
        let data = &packet.message["payload"];
        match packet.message["type"].as_str() {
            Some("SessionEnding") => break,
            Some("SceneApplied") => {
                revision = data["revision"]
                    .as_str()
                    .context("missing revision")?
                    .parse()?;
                pending = false;
            }
            Some("Error" | "SceneRejected") => bail!("desktop rejected settings scene"),
            Some("Cancel") => states.clear(),
            Some("InputEvent") if !pending => {
                let Some(id) = data["target_node_id"].as_str() else {
                    continue;
                };
                let Some(widget) = widgets.get_mut(id) else {
                    continue;
                };
                let phase = match data["phase"].as_str() {
                    Some("press") => Phase::Press,
                    Some("drag") => Phase::Drag,
                    Some("release") => Phase::Release,
                    _ => continue,
                };
                let event = PointerEvent {
                    phase,
                    interaction_id: data["interaction_id"]
                        .as_str()
                        .context("missing interaction")?
                        .into(),
                    local: [
                        data["local_x"].as_f64().context("missing x")? as f32,
                        data["local_y"].as_f64().context("missing y")? as f32,
                    ],
                };
                let interaction = states.entry(id.into()).or_default();
                let release_slider = widget.kind == Kind::Slider && phase == Phase::Release
                    && interaction.pressed && interaction.interaction_id.as_deref() == Some(&event.interaction_id);
                let action = match interaction.apply(widget, &event) {
                    _ if release_slider => {
                        message = if request(&broker, "volume", json!(widget.value.round() as u32)).is_ok() {
                            ""
                        } else {
                            "音量设置未获接受"
                        };
                        state = request(&broker, "state", Value::Null)?;
                        dirty = true;
                        continue;
                    }
                    Some(Action::Activated(action)) => action,
                    _ => continue,
                };
                message = "";
                match action.as_str() {
                    "close" => break,
                    "back" => page = page.saturating_sub(1),
                    "next" => page += 1,
                    _ if action.starts_with("tab:") => {
                        tab = action[4..].parse()?;
                        page = 0;
                    }
                    _ => {
                        if activate(&broker, &action).is_err() {
                            message = "设置未获接受";
                        }
                    }
                }
                state = request(&broker, "state", Value::Null)?;
                dirty = true;
            }
            _ => {}
        }
    }
    Ok(())
}
