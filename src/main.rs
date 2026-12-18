// SPDX-License-Identifier: GPL-3.0-or-later
mod pages;
mod panel;
use panel::{LEFT, LOGICAL, SHEET, SIZE_M, WIDTH};
mod zhiwei;
use anyhow::{Context, Result, bail, ensure};
use pages::{HOME, LAYOUT, Pages, SEARCH, SPACE, STORAGE};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
};
use xr_component_ipc::{Client, SeqPacket};
use xr_spatial_kit::{Action, InteractionState, Kind, Phase, PointerEvent, Scene, Widget};

const PRESETS: [(&str, &str); 5] = [
    ("qingkong", "晴空"),
    ("liuxia", "流霞"),
    ("xingye", "星野"),
    ("lingtou", "灵透"),
    ("jingtou", "晶透"),
];
const SKINS: [(&str, &str); 4] = [
    ("optical_crystal_core", "澄光晶核"),
    ("origami_sky_bird", "折纸晶鸟"),
    ("porcelain_spirit", "瓷釉小宠"),
    ("light_only", "纯光影"),
];
const PANEL: &str = "settings-panel";

fn request(socket: &Path, action: &str, value: Value) -> Result<Value> {
    let peer = SeqPacket::connect(socket)?;
    peer.send(&json!({"action":action,"value":value}), &[])?;
    let packet = peer.recv(35000)?.context("settings broker timed out")?;
    ensure!(
        packet.fds.is_empty() && packet.message["ok"] == true,
        "{}",
        packet.message["error"]
            .as_str()
            .unwrap_or("settings request rejected")
    );
    Ok(packet.message["result"].clone())
}

fn label(scene: &mut Scene, id: &str, rect: [f32; 4], text: &str, style: &str) {
    scene.push(Widget::text(id, rect, text, style).parent(PANEL));
}

fn toggle(scene: &mut Scene, y: f32, name: &str, action: &str, value: &Value) -> bool {
    let Some(on) = value.as_bool() else {
        return false;
    };
    let id = format!("setting-{action}");
    scene.push(Widget::card(&id, [LEFT, y, WIDTH, 76.], SHEET).parent(PANEL));
    scene.push(
        Widget::text(
            &format!("{id}-label"),
            [24., 0., 644., 76.],
            name,
            "text.primary",
        )
        .parent(&id),
    );
    scene.push(
        Widget::button(
            &format!("{id}-switch"),
            [WIDTH - 170., 6., 156., 64.],
            if on { "已开启" } else { "已关闭" },
            &format!("{action}:{}", !on),
            if on { "button.primary" } else { "tile.active" },
        )
        .parent(&id),
    );
    true
}

fn appearance(scene: &mut Scene, state: &Value, page: usize) -> bool {
    use xr_spatial_kit::controls::{cover, pill};
    let presets: Vec<_> = PRESETS
        .iter()
        .filter(|(id, _)| {
            state["presets"]
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v == id))
        })
        .collect();
    let saved: Vec<_> = state["saved"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let active = state["active_theme"]
        .as_str()
        .unwrap_or("")
        .trim_start_matches("aether.");
    label(
        scene,
        "themes-title",
        [LEFT, 96., WIDTH, 36.],
        "天象",
        "text.primary",
    );
    // The two rows share a pager but have different capacities. Keep the last
    // populated row visible while the other row still has entries to show.
    let preset_page = page.min(presets.len().saturating_sub(1) / 4);
    let saved_page = page.min(saved.len().saturating_sub(1) / 2);
    for (i, (id, title)) in presets.iter().skip(preset_page * 4).take(4).enumerate() {
        cover(
            scene,
            PANEL,
            [LEFT + i as f32 * 223., 142., 207., 122.],
            id,
            title,
            active == *id,
            true,
        );
    }
    label(
        scene,
        "skins-title",
        [LEFT, 276., WIDTH, 36.],
        "空间伴生体",
        "text.primary",
    );
    for (i, (skin, title)) in SKINS.iter().enumerate() {
        let id = format!("skin-{i}");
        let selected = state["skin"] == *skin;
        scene.push(
            Widget::button(
                &id,
                [LEFT + i as f32 * 223., 322., 207., 122.],
                "",
                &format!("skin:{skin}"),
                if selected {
                    "cover.selected"
                } else {
                    "cover.surface"
                },
            )
            .parent(PANEL),
        );
        scene.push(
            Widget::icon(
                &format!("{id}-art"),
                if *skin == "light_only" {
                    [59., 4., 89., 80.]
                } else {
                    [14., 4., 179., 80.]
                },
                &format!("xr-skin-{skin}"),
                "tile.surface",
            )
            .parent(&id),
        );
        if selected {
            scene.push(
                Widget::icon(
                    &format!("{id}-frame"),
                    [0., 0., 207., 122.],
                    "xr-cover-frame-symbolic",
                    "cover.selected",
                )
                .parent(&id),
            );
        }
        scene.push(
            Widget::text(
                &format!("{id}-name"),
                [8., 86., 191., 32.],
                title,
                "label.center",
            )
            .parent(&id),
        );
    }
    toggle(
        scene,
        462.,
        "全屏观影时收起伴生体",
        "convergence",
        &state["fullscreen_convergence"],
    );
    if !active.is_empty() {
        pill(
            scene,
            PANEL,
            "save",
            [LEFT, 556., 282., 74.],
            "保存当前天象",
            "save",
            false,
        );
    }
    for (i, id) in saved.iter().skip(saved_page * 2).take(2).enumerate() {
        let title = PRESETS
            .iter()
            .find(|(key, _)| Some(*key) == id.strip_prefix("aether."))
            .map_or(*id, |v| v.1);
        pill(
            scene,
            PANEL,
            &format!("restore-{i}"),
            [642. + i as f32 * 297., 556., 281., 74.],
            &format!("恢复 · {title}"),
            &format!("restore:{id}"),
            false,
        );
    }
    presets.len() > (page + 1) * 4 || saved.len() > (page + 1) * 2
}

fn controller_page(s: &mut Scene, state: &Value, confirm: Option<&str>) {
    let info = &state["controllers"];
    if info["available"] != true && confirm.is_none() {
        xr_spatial_kit::controls::notice(
            s,
            PANEL,
            "controller-status",
            [LEFT, 120., WIDTH, 72.],
            "当前没有可管理的手柄",
        );
        return;
    }
    if let Some(hand) = confirm {
        let name = if hand == "left" {
            "左手柄"
        } else {
            "右手柄"
        };
        xr_spatial_kit::controls::confirmation(
            s,
            PANEL,
            [224., 170., 800., 396.],
            &format!("解除{name}配对？"),
            "解除后需按手柄组合键重新配对。",
            ("cancel-forget", "保留配对"),
            ("confirm-forget", "确认解除"),
        );
        label(
            s,
            "forget-backup",
            [224., 368., 800., 56.],
            "若这是最后一只手柄，请先确认可用手势或头显按键。",
            "text.secondary",
        );
        return;
    }
    for (i, (side, title)) in [("left", "左手柄"), ("right", "右手柄")]
        .into_iter()
        .enumerate()
    {
        let x = LEFT + i as f32 * (panel::HALF + panel::GAP);
        let h = &info["hands"][i];
        let id = format!("hand-{side}");
        s.push(Widget::card(&id, [x, 100., panel::HALF, 302.], SHEET).parent(PANEL));
        let status = h["status"].as_str().unwrap_or("暂无读数");
        s.push(
            Widget::text(
                &format!("{id}-title"),
                [24., 12., 382., 46.],
                &format!("{title} · {status}"),
                "text.primary",
            )
            .parent(&id),
        );
        let level = h["percent"].as_u64();
        let power = level
            .map(|v| {
                if v <= 20 {
                    format!("低电量  {v}%")
                } else {
                    format!("{v}%")
                }
            })
            .unwrap_or_else(|| "电量待回报".into());
        s.push(
            Widget::text(
                &format!("{id}-level"),
                [24., 62., 382., 36.],
                &power,
                "taskbar.status",
            )
            .parent(&id),
        );
        let filled = level.unwrap_or(0) as f32 * 382. / 100.;
        if filled < 382. {
            s.push(
                Widget::card(
                    &format!("{id}-track"),
                    [24. + filled, 108., 382. - filled, 12.],
                    "dock.pill-on",
                )
                .parent(&id),
            );
        }
        if filled > 0. {
            s.push(
                Widget::card(
                    &format!("{id}-fill"),
                    [24., 108., filled, 12.],
                    "button.primary",
                )
                .parent(&id),
            );
        }
        let paired = h["paired"].as_bool();
        let shared_pair = info["shared_pair"] == true;
        for (op, text, y, enabled) in [
            ("vibrate", "测试轻振", 140., h["link"] == true),
            (
                if paired == Some(true) {
                    "prepare_forget"
                } else {
                    "pair"
                },
                if shared_pair {
                    if paired == Some(true) {
                        "接收器已配对"
                    } else {
                        "使用下方接收器配对"
                    }
                } else if paired == Some(true) {
                    "解除配对"
                } else {
                    "配对"
                },
                216.,
                !shared_pair && paired.is_some() && h["searching"] != true,
            ),
        ] {
            let action = format!("{op}:{side}");
            s.push(
                Widget::button(
                    &format!("{id}-{op}"),
                    [20., y, 390., 64.],
                    text,
                    &action,
                    "dock.pill",
                )
                .enabled(enabled)
                .parent(&id),
            );
        }
    }
    if info["shared_pair"] == true {
        label(
            s,
            "receiver-pair-info",
            [LEFT, 420., WIDTH, 76.],
            "此接收器支持手动配对，保留已有绑定。",
            "text.secondary",
        );
    } else {
        toggle(
            s,
            420.,
            "无手柄开机自动配对",
            "auto_pair",
            &info["auto_pair"],
        );
    }
    let both = info["hands"].as_array().is_some_and(|hs| {
        if info["shared_pair"] == true {
            return hs.len() == 2
                && hs.iter().any(|h| h["paired"] != true)
                && hs.iter().all(|h| h["searching"] != true);
        }
        hs.len() == 2
            && hs
                .iter()
                .all(|h| h["paired"] == false && h["searching"] == false)
    });
    s.push(
        Widget::button(
            "pair-both",
            [LEFT, 512., WIDTH, 64.],
            if info["shared_pair"] == true {
                "开始接收器配对"
            } else {
                "配对双手柄"
            },
            "pair:both",
            "dock.pill",
        )
        .enabled(both)
        .parent(PANEL),
    );
    if info["hands"]
        .as_array()
        .is_some_and(|hs| hs.iter().any(|h| h["searching"] == true))
    {
        label(
            s,
            "search-guide",
            [LEFT, 584., WIDTH, 48.],
            "左 Menu＋Y，右 Home＋B。长按至振动后松开。",
            "text.secondary",
        );
    }
}

fn wireless_page(scene: &mut Scene, stream: &Value, page: usize) -> bool {
    let paired = stream["paired"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let button = |scene: &mut Scene, id: &str, rect, text: &str, action: &str, active: bool| {
        xr_spatial_kit::controls::pill(scene, PANEL, id, rect, text, action, active);
    };
    if page > 0 {
        label(
            scene,
            "paired-title",
            [LEFT, 100., WIDTH, 56.],
            "已配对头显",
            "taskbar.heading",
        );
        for (i, headset) in paired.iter().skip((page - 1) * 4).take(4).enumerate() {
            let y = 176. + i as f32 * 104.;
            if let (Some(name), Some(key)) = (headset["name"].as_str(), headset["key"].as_str()) {
                label(
                    scene,
                    &format!("headset-{i}"),
                    [LEFT, y, 570., 72.],
                    name,
                    "text.primary",
                );
                button(
                    scene,
                    &format!("revoke-{i}"),
                    [940., y, 280., 72.],
                    "解除配对",
                    &format!("wivrn_revoke:{key}"),
                    false,
                );
            }
        }
        return paired.len() > page * 4;
    }
    let connected = stream["connected"] == true;
    let status = if connected {
        format!("已连接 · {}", stream["headset"].as_str().unwrap_or(""))
    } else {
        "等待头显连接".into()
    };
    label(
        scene,
        "stream-status",
        [LEFT, 100., 550., 72.],
        &status,
        "taskbar.heading",
    );
    if connected {
        button(
            scene,
            "disconnect",
            [940., 100., 280., 72.],
            "断开",
            "wivrn_disconnect",
            false,
        );
    }
    let pairing = stream["pairing"] == true;
    let pin = stream["pin"].as_str().unwrap_or("");
    label(
        scene,
        "pair-status",
        [LEFT, 196., 560., 72.],
        &format!("配对 PIN   {pin}"),
        "text.primary",
    );
    button(
        scene,
        "pair",
        [940., 196., 280., 72.],
        if pairing {
            "取消配对"
        } else {
            "开启配对"
        },
        if pairing {
            "wivrn_pair:false"
        } else {
            "wivrn_pair:true"
        },
        pairing,
    );
    label(
        scene,
        "codec-title",
        [LEFT, 300., WIDTH, 50.],
        "视频编码 · 下次连接生效",
        "text.primary",
    );
    for (i, codec) in ["auto", "h264", "h265", "av1"].iter().enumerate() {
        button(
            scene,
            &format!("codec-{codec}"),
            [LEFT + 223. * i as f32, 364., 207., 72.],
            if *codec == "auto" { "自动" } else { codec },
            &format!("wivrn_codec:{codec}"),
            stream["codec"] == *codec,
        );
    }
    if let Some(rate) = stream["bitrate_bps"].as_u64() {
        label(
            scene,
            "stream-rate",
            [LEFT, 468., 500., 72.],
            &format!("码率   {:.1} Mb/s", rate as f64 / 1e6),
            "taskbar.status",
        );
        button(
            scene,
            "bitrate-settings",
            [880., 468., 340., 72.],
            "在头显调整码率",
            "wivrn_bitrate_settings",
            false,
        );
    }
    !paired.is_empty()
}

fn phone_controls(scene: &mut Scene, state: &Value, page: usize, view: &str) -> bool {
    let button = |scene: &mut Scene, action: &str, x, y, w, label: &str| {
        let id = action.replace(':', "-");
        scene.push(Widget::button(&id, [x, y, w, 74.], label, action, SHEET).parent(PANEL));
    };
    if view == "apps" {
        if page == 0 {
            xr_spatial_kit::controls::back(scene, PANEL, "phone-home", "phone:home", [24., 12.]);
        }
        for (i, entry) in state["apps"].as_array().into_iter().flatten().enumerate() {
            toggle(
                scene,
                140. + i as f32 * 94.,
                entry["label"].as_str().unwrap_or("应用"),
                &format!("phone-app-{i}"),
                &entry["visible"],
            );
        }
        return state["app_count"].as_u64().unwrap_or(0) > ((page + 1) * 4) as u64;
    }
    let linked = state["connected"] == true;
    let enabled = state["enabled"] == true;
    let line = if linked {
        format!(
            "{} · {}% · 新通知 {}",
            state["device_name"].as_str().unwrap_or("Android 手机"),
            state["battery"],
            state["notifications"]
        )
    } else if let Some(code) = state["code"].as_str() {
        format!("在手机输入 {code}")
    } else if enabled {
        format!(
            "Lumen {} · 等待手机",
            state["instance"].as_str().unwrap_or("")
        )
    } else {
        "手机互联已关闭".to_owned()
    };
    label(
        scene,
        "phone-status",
        [LEFT, 100., WIDTH, 68.],
        &line,
        "taskbar.heading",
    );
    button(
        scene,
        "phone:enable",
        LEFT,
        186.,
        panel::HALF,
        if enabled {
            "关闭连接"
        } else {
            "开启连接"
        },
    );
    if enabled {
        let paired = state["paired"] == true;
        button(
            scene,
            if paired { "phone:unlink" } else { "phone:pair" },
            790.,
            186.,
            panel::HALF,
            if paired {
                "解除配对"
            } else {
                "开始配对"
            },
        );
    }
    if linked {
        button(scene, "phone:apps", LEFT, 278., panel::HALF, "应用显隐");
        button(
            scene,
            "phone:notifications",
            790.,
            278.,
            panel::HALF,
            if state["notice_sync"] == false {
                "开启通知同步"
            } else {
                "关闭通知同步"
            },
        );
        label(
            scene,
            "phone-mode",
            [LEFT, 380., WIDTH, 64.],
            if state["multiscreen"] == true {
                "多窗虚拟屏"
            } else {
                "标准单屏"
            },
            "taskbar.heading",
        );
    } else if let Some(code) = state["code"]
        .as_str()
        .filter(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_digit()))
    {
        scene.push(
            Widget::icon(
                "phone-pair-qr",
                [LEFT, 292., 278., 278.],
                &format!("lumen-pair-{code}"),
                "text.primary",
            )
            .parent(PANEL),
        );
        label(
            scene,
            "phone-code",
            [666., 362., 510., 80.],
            code,
            "taskbar.heading",
        );
    }
    false
}

fn route(
    tab: usize,
    page: usize,
    phone_view: &str,
    confirm: bool,
    bluetooth: &Value,
) -> xr_component_ipc::PanelRoute {
    let path: &[&str] = if tab == 4 && phone_view == "apps" {
        &["phone-apps"]
    } else {
        &[]
    };
    let mut route = xr_component_ipc::PanelRoute::new(
        xr_component_ipc::PanelLayer::Task,
        path,
        confirm || tab == 2 && xr_spatial_kit::bluetooth::modal(bluetooth),
    );
    let page = if tab == 2 {
        bluetooth["page"].as_u64().unwrap_or(0) as usize
    } else {
        page
    };
    if page > 0 {
        route.path.push(format!("tab-{tab}-page-{page}"));
    }
    route
}

// Page numbers remain one bounded route step, even for long device lists.
fn previous(tab: usize, page: &mut usize, view: &mut &str) -> bool {
    if *page > 0 {
        *page -= 1;
    } else if tab == 4 && *view == "apps" {
        *view = "home";
    } else {
        return false;
    }
    true
}

fn refresh_phone_page(broker: &Path, state: &mut Value, view: &str, page: usize) {
    let (key, query) = if view == "cloud" {
        ("remote_android", json!({"page":page}))
    } else {
        ("phone_link", json!({"op":"status","page":page}))
    };
    state[key] = request(broker, key, query).unwrap_or_else(|error| {
        eprintln!("refresh {key} on navigation: {error:#}");
        json!({"available":false, "unavailable":true})
    });
}

fn navigation(
    tab: usize,
    page: usize,
    view: &str,
    modal: bool,
    bt: &Value,
    pages: &Pages,
) -> xr_component_ipc::PanelRoute {
    let mut r = route(tab, page, view, modal, bt);
    if !pages.history.is_empty() {
        r.path.insert(0, format!("settings-{tab}"));
    }
    r
}

fn scene(
    state: &Value,
    tab: usize,
    page: usize,
    phone_view: &str,
    message: &str,
    confirm: Option<&str>,
    agent: &zhiwei::Zhiwei,
    pages: &Pages,
) -> Scene {
    use xr_spatial_kit::controls::volume_slider;
    let distance = pages.distance();
    let mut scene = Scene::new(LOGICAL, SIZE_M, [0., 1.55, -distance], "world_locked");
    let navigation = navigation(
        tab,
        page,
        phone_view,
        confirm.is_some() || agent.modal(),
        &state["bluetooth"],
        pages,
    );
    let modal = navigation.modal;
    let nested = !navigation.path.is_empty();
    xr_spatial_kit::controls::panel(
        &mut scene,
        Widget::horizon_panel(PANEL, LOGICAL, SIZE_M, -12., 5., distance),
        "settings",
        "background",
        navigation,
    );
    if modal {
        if agent.modal() {
            agent.render(&mut scene);
        } else if confirm.is_some() {
            controller_page(&mut scene, state, confirm);
        } else {
            xr_spatial_kit::bluetooth::cards(
                &mut scene,
                PANEL,
                [200., 100., 848., 536.],
                &state["bluetooth"],
            );
        }
        return scene;
    }
    let title = |n: usize| {
        if n == 1 && (state["wivrn"].is_object() || pages.wireless()) {
            "WiVRn 无线串流"
        } else {
            pages::TITLES[n]
        }
    };
    panel::header(
        &mut scene,
        nested,
        title(tab),
        !matches!(tab, 4 | zhiwei::TAB | SEARCH)
            && !pages.history.iter().any(|(id, _)| *id == SEARCH),
    );
    if nested && !(tab == 4 && phone_view == "apps" && page == 0) {
        let action = if tab == 2 && state["bluetooth"]["page"].as_u64().unwrap_or(0) > 0 {
            "bt:prev"
        } else {
            "back"
        };
        xr_spatial_kit::controls::back(&mut scene, PANEL, "settings-back", action, [24., 12.]);
    }
    for (i, &(dest, icon)) in pages::RAIL.iter().enumerate() {
        scene.push(
            Widget::button(
                &format!("tab-{dest}"),
                [24., 100. + i as f32 * 86., 276., 70.],
                title(dest),
                &format!("tab:{dest}"),
                if pages.group(tab) == dest {
                    "button.primary"
                } else {
                    "app.cell"
                },
            )
            .with_icon(icon)
            .parent(PANEL),
        );
    }
    let mut next = false;
    let mut y = 100.;
    let controls = &state["controls"];
    match tab {
        zhiwei::TAB => agent.render(&mut scene),
        0 => next = appearance(&mut scene, state, page),
        1 if state["wivrn"].is_object() => next = wireless_page(&mut scene, &state["wivrn"], page),
        1 => {
            if page == 0 {
                controller_page(&mut scene, state, confirm);
                scene.push(
                    Widget::button(
                        "input-preferences",
                        [LEFT, 646., 460., 66.],
                        "输入偏好",
                        "go:24",
                        SHEET,
                    )
                    .parent(PANEL),
                );
                next = false;
            }
        }
        2 => {
            toggle(&mut scene, 100., "无线网络", "wifi", &controls["wifi"]);
            // Failed Wi-Fi changes share the status row with Bluetooth.
            let mut bt = state["bluetooth"].clone();
            if !message.is_empty() {
                bt["error"] = json!(message);
            }
            xr_spatial_kit::bluetooth::cards(&mut scene, PANEL, [LEFT, 194., WIDTH, 514.], &bt);
        }
        3 => {
            if state["levels"]["volume"].is_number() {
                label(
                    &mut scene,
                    "volume-heading",
                    [LEFT, 106., WIDTH, 46.],
                    "扬声器音量",
                    "text.primary",
                );
                volume_slider(
                    &mut scene,
                    PANEL,
                    [LEFT, 170., WIDTH, 64.],
                    state["levels"]["volume"].as_f64(),
                    controls["mute"].as_bool(),
                );
            } else {
                label(
                    &mut scene,
                    "no-audio",
                    [LEFT, 110., WIDTH, 62.],
                    "当前没有可调节的音频输出",
                    "text.secondary",
                );
            }
            xr_spatial_kit::controls::pill(
                &mut scene,
                PANEL,
                "phone-notices",
                [LEFT, 280., WIDTH, 76.],
                "手机通知同步",
                "go:4",
                false,
            );
            panel::item(
                &mut scene,
                "audio-devices",
                [LEFT, 378., WIDTH, 100.],
                "go:25",
                "layers",
                "音频设备",
                "播放、录音与麦克风静音",
            );
            panel::item(
                &mut scene,
                "notifications",
                [LEFT, 496., WIDTH, 100.],
                "go:26",
                "apps",
                "通知管理",
                "免打扰与按应用设置",
            );
        }
        4 if phone_view != "cloud" => {
            scene.push(
                Widget::button(
                    "cloud-tab",
                    [888., 18., 252., 60.],
                    "远程安卓",
                    "phone:cloud",
                    "dock.pill",
                )
                .parent(PANEL),
            );
            next = phone_controls(&mut scene, &state["phone_link"], page, phone_view);
        }
        4 => {
            scene.push(
                Widget::button(
                    "phone-tab",
                    [888., 18., 252., 60.],
                    "手机互联",
                    "phone:home",
                    "dock.pill",
                )
                .parent(PANEL),
            );
            let remote = &state["remote_android"];
            let status = match remote["state"].as_str() {
                Some("active") => "已连接",
                Some("idle" | "frozen") => "已断开",
                _ => "未配置可用连接",
            };
            label(
                &mut scene,
                "android-status",
                [LEFT, 100., WIDTH, 60.],
                &format!("远程安卓 · {status}"),
                "taskbar.heading",
            );
            if remote["state"].is_string() {
                toggle(
                    &mut scene,
                    170.,
                    "连接远程安卓",
                    "remote_android",
                    &json!(remote["state"] == "active"),
                );
            }
            if remote["state"] == "active" {
                let apps = remote["apps"].as_array();
                label(
                    &mut scene,
                    "android-apps",
                    [LEFT, 256., WIDTH, 42.],
                    &format!(
                        "已同步 {} 个应用 · 新通知 {} 条",
                        remote["count"].as_u64().unwrap_or(0),
                        remote["notifications"].as_u64().unwrap_or(0)
                    ),
                    "text.primary",
                );
                for (i, app) in apps.into_iter().flatten().enumerate() {
                    if let Some(name) = app["label"].as_str() {
                        toggle(
                            &mut scene,
                            306. + i as f32 * 84.,
                            name,
                            &format!("android-entry-{i}"),
                            &app["visible"],
                        );
                    }
                }
                next = remote["count"]
                    .as_u64()
                    .is_some_and(|n| n as usize > (page + 1) * 4);
            }
        }
        5 => {
            toggle(
                &mut scene,
                y,
                "受保护窗口快照",
                "snapshot_access",
                &state["snapshot_access"],
            );
            y += 94.;
            label(
                &mut scene,
                "audit-title",
                [LEFT, y, WIDTH, 48.],
                "快照记录 · 每次访问均需手柄确认",
                "text.primary",
            );
            let events: Vec<_> = state["snapshot_events"]
                .as_array()
                .into_iter()
                .flatten()
                .rev()
                .collect();
            for (i, event) in events.iter().skip(page * 4).take(4).enumerate() {
                let outcome = match event[1].as_str() {
                    Some("approved") => "已批准",
                    Some("requested") => "等待确认",
                    Some("cancelled") => "已取消",
                    Some("delivered") => "已交付只读快照",
                    Some("disconnected") => "请求者已退出",
                    _ => continue,
                };
                label(
                    &mut scene,
                    &format!("audit-{i}"),
                    [LEFT, y + 64. + i as f32 * 68., WIDTH, 56.],
                    &format!("#{}  {outcome}", event[0]),
                    "text.secondary",
                );
            }
            next = events.len() > (page + 1) * 4;
        }
        _ => next = pages.render(&mut scene, tab, page, state),
    }
    let paging = page > 0 || next;
    if paging {
        xr_spatial_kit::page::pager(
            &mut scene,
            PANEL,
            [932., 652., 288., 64.],
            page,
            next,
            true,
            ["back", "next"],
        );
    }
    if tab != 2 {
        xr_spatial_kit::controls::notice(
            &mut scene,
            PANEL,
            "message",
            [LEFT, 656., if paging { 570. } else { WIDTH }, 54.],
            message,
        );
    }
    pages.apply_type(&mut scene);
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
    let mut initial_tab = HOME;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--wm" {
            desktop = args.next().context("WM socket required")?.into();
        } else if arg == "--zhiwei" {
            initial_tab = zhiwei::TAB;
        } else if arg == "--phone" {
            initial_tab = 4;
        } else if arg == "--controllers" {
            initial_tab = 1;
        } else if arg == "--settings" {
            broker = args.next().context("broker socket required")?.into();
        } else {
            bail!(
                "usage: xr-settings [--wm SOCKET] [--settings SOCKET] [--controllers | --phone | --zhiwei]"
            );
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
    let bt_socket = broker.clone();
    let mut bluetooth = xr_spatial_kit::bluetooth::BluetoothPanel::new("settings", move |value| {
        request(&bt_socket, "bluetooth", value)
    });
    let mut pages = Pages::default();
    pages.refresh_experience(&broker)?;
    let mut state = if initial_tab == HOME {
        json!({"device_capability_profile":client.welcome["device_capability_profile"]})
    } else {
        request(&broker, "state", Value::Null)?
    };
    let mut revision = 0u64;
    let mut phone_view = if initial_tab == 4 { "home" } else { "cloud" };
    if initial_tab == 4 {
        state["phone_link"] = request(&broker, "phone_link", json!({"op":"status"}))?;
    }
    let (mut tab, mut page) = (initial_tab, 0usize);
    let mut widgets = BTreeMap::<String, Widget>::new();
    let mut states = BTreeMap::<String, InteractionState>::new();
    let mut nodes = BTreeMap::new();
    let (mut dirty, mut pending) = (true, false);
    let mut message = if pages.load(&broker, tab, page).is_ok() {
        ""
    } else {
        "系统信息暂不可用"
    };
    let mut agent = zhiwei::Zhiwei::default();
    if tab == zhiwei::TAB && agent.load(&broker).is_err() {
        message = "读取知微设置失败";
    }
    let mut confirmation: Option<(String, Value, std::time::Instant)> = None;
    let mut last_probe = std::time::Instant::now();
    let mut last_input = std::time::Instant::now();
    loop {
        let idle = pages.experience["idle"]
            .as_str()
            .and_then(|v| v.parse::<u64>().ok());
        if idle.is_some_and(|m| last_input.elapsed().as_secs() >= m * 60) {
            break;
        }
        if tab == pages::UPDATES && pages.installing() && last_probe.elapsed().as_secs() >= 2 {
            last_probe = std::time::Instant::now();
            if pages.load(&broker, tab, page).is_err() {
                message = "无法读取安装状态";
            }
            dirty = true;
        }
        if tab == zhiwei::TAB
            && agent.busy()
            && last_probe.elapsed() >= std::time::Duration::from_secs(1)
        {
            last_probe = std::time::Instant::now();
            match agent.poll(&broker) {
                Ok(changed) => dirty |= changed,
                Err(_) => {
                    message = "读取更新状态失败，请重新读取";
                    agent = zhiwei::Zhiwei::default();
                    dirty = true;
                }
            }
        }
        if tab == STORAGE
            && pages.scanning()
            && last_probe.elapsed() >= std::time::Duration::from_millis(300)
        {
            last_probe = std::time::Instant::now();
            if pages.poll(&broker).is_err() {
                message = "无法完成个人文件统计";
            }
            dirty = true;
        }
        if bluetooth.update(tab == 2)? {
            state["bluetooth"] = bluetooth.state.clone();
            dirty = true;
        }
        if matches!(tab, 1 | 4) && last_probe.elapsed() >= std::time::Duration::from_secs(1) {
            last_probe = std::time::Instant::now();
            let key = if tab == 1 && state["wivrn"].is_object() {
                "wivrn"
            } else if tab == 1 {
                "controllers"
            } else if phone_view == "cloud" {
                "remote_android"
            } else {
                "phone_link"
            };
            let observed = request(
                &broker,
                key,
                if key == "phone_link" {
                    json!({"op":"status","page":page})
                } else if tab == 4 {
                    json!({"page":page})
                } else {
                    Value::Null
                },
            );
            let observed = if key == "wivrn" {
                observed?
            } else {
                observed.unwrap_or_else(|_| json!({"available":false}))
            };
            if observed != state[key] {
                if tab == 4 && phone_view == "cloud" {
                    let count = observed["count"].as_u64().unwrap_or(0) as usize;
                    page = page.min(count.saturating_sub(1) / 4);
                }
                state[key] = observed;
                dirty = true;
            }
            if confirmation
                .as_ref()
                .is_some_and(|c| c.2.elapsed().as_secs() >= 20)
            {
                confirmation = None;
                message = "确认已超时";
                dirty = true;
            }
        }
        if dirty && !pending {
            let model = scene(
                &state,
                tab,
                page,
                phone_view,
                message,
                confirmation.as_ref().map(|c| c.0.as_str()),
                &agent,
                &pages,
            );
            let (operations, new_nodes) = model.delta(&nodes);
            if operations.is_empty() {
                dirty = false;
                continue;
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
        let Some(packet) = client.recv(if tab == 2 {
            100
        } else if matches!(tab, 1 | 4)
            || (tab == pages::UPDATES && pages.installing())
            || agent.busy()
            || (tab == STORAGE && pages.scanning())
        {
            500
        } else if idle.is_some() {
            5000
        } else {
            -1
        })?
        else {
            continue;
        };
        ensure!(packet.fds.is_empty(), "unexpected descriptor");
        let data = &packet.message["payload"];
        if matches!(
            packet.message["type"].as_str(),
            Some("InputEvent" | "ComponentCommand")
        ) {
            last_input = std::time::Instant::now();
        }
        match packet.message["type"].as_str() {
            Some("ComponentCommand") if data["panel"] == "settings" => {
                let active = navigation(
                    tab,
                    page,
                    phone_view,
                    confirmation.is_some() || agent.modal(),
                    &bluetooth.state,
                    &pages,
                );
                if !active.accepts(data) {
                    continue;
                }
                match data["intent"].as_str() {
                    Some("hide") => break,
                    Some("back") => {
                        if agent.modal() {
                            agent.cancel();
                        } else if confirmation.is_some() {
                            confirmation = None;
                        } else if tab == 2 && active.modal {
                            bluetooth.cancel_prompt()?;
                            state["bluetooth"] = bluetooth.state.clone();
                        } else if tab == 2 && bluetooth.state["page"].as_u64().unwrap_or(0) > 0 {
                            bluetooth.action("prev")?;
                        } else if previous(tab, &mut page, &mut phone_view)
                            || pages.pop(&mut tab, &mut page)
                        {
                            if tab == 4 {
                                refresh_phone_page(&broker, &mut state, phone_view, page);
                            }
                        } else {
                            continue;
                        }
                        states.clear();
                        message = if pages.load(&broker, tab, page).is_ok() {
                            ""
                        } else {
                            "无法读取设置"
                        };
                        dirty = true;
                    }
                    _ => {}
                }
            }
            Some("SessionEnding") => break,
            Some("DeviceCapabilityProfile") => {
                state["horizontal_fov_deg"] = data["fov_horizontal_deg"].clone();
                state["device_capability_profile"] = data.clone();
                dirty = true;
            }
            Some("SceneApplied") => {
                revision = data["revision"]
                    .as_str()
                    .context("missing revision")?
                    .parse()?;
                pending = false;
            }
            Some("Error" | "SceneRejected") => bail!("desktop rejected settings scene"),
            Some("Cancel") => states.clear(),
            Some("InputEvent") if tab == SEARCH && data["phase"] == "keyboard" => {
                if pages.keyboard(data) {
                    page = 0;
                    dirty = true;
                }
            }
            Some("InputEvent") if tab == zhiwei::TAB && data["phase"] == "keyboard" => {
                dirty |= agent.keyboard(data);
            }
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
                let release_slider = widget.kind == Kind::Slider
                    && phase == Phase::Release
                    && interaction.pressed
                    && interaction.interaction_id.as_deref() == Some(&event.interaction_id);
                let action = match interaction.apply(widget, &event) {
                    _ if release_slider => {
                        message = if request(&broker, "volume", json!(widget.value.round() as u32))
                            .is_ok()
                        {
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
                if tab == zhiwei::TAB && (action.starts_with("z-") || action == "entry") {
                    message = agent
                        .action(&broker, &action)
                        .unwrap_or("操作失败，请检查凭据或软件包服务");
                    dirty = true;
                    continue;
                }
                if let Some(op) = action.strip_prefix("bt:") {
                    bluetooth.action(op)?;
                    state["bluetooth"] = bluetooth.state.clone();
                    dirty = true;
                    continue;
                }
                let prior = tab;
                let handled = match pages.action(&broker, &mut tab, &mut page, &action) {
                    Ok(handled) => handled,
                    Err(_) => {
                        message = "未能更改设置";
                        dirty = true;
                        continue;
                    }
                };
                if std::mem::take(&mut pages.completed) {
                    message = "操作已完成";
                }
                match action.as_str() {
                    _ if handled => {}
                    "close" => break,
                    _ if action.starts_with("light:") => {
                        if request(&broker, "brightness", json!(action[6..].parse::<u64>()?))
                            .is_err()
                        {
                            message = "亮度设置未获接受";
                        }
                    }
                    "cancel-forget" => confirmation = None,
                    "confirm-forget" => {
                        if let Some((hand, token, _)) = confirmation.take() {
                            message = if request(
                                &broker,
                                "confirm_forget",
                                json!({"hand":hand,"token":token}),
                            )
                            .is_ok()
                            {
                                "已提交解除请求，等待手柄状态回报"
                            } else {
                                "解除请求已失效"
                            };
                        }
                    }
                    _ if action.starts_with("prepare_forget:") => {
                        let hand = &action["prepare_forget:".len()..];
                        match request(&broker, "prepare_forget", json!(hand)) {
                            Ok(v) => {
                                confirmation = Some((
                                    hand.into(),
                                    v["token"].clone(),
                                    std::time::Instant::now(),
                                ))
                            }
                            Err(_) => message = "当前无法解除配对",
                        }
                    }
                    _ if action.starts_with("android-entry-") => {
                        if let Some((index, visible)) = action[14..].split_once(':')
                            && let Ok(i) = index.parse::<usize>()
                            && let Ok(v) = visible.parse::<bool>()
                            && let Some(pkg) =
                                state["remote_android"]["apps"][i]["package"].as_str()
                            && request(
                                &broker,
                                "remote_visibility",
                                json!({"package":pkg,"visible":v}),
                            )
                            .is_err()
                        {
                            message = "应用显示状态未获接受";
                        }
                    }
                    "phone:cloud" | "phone:apps" | "phone:home" => {
                        phone_view = match action.as_str() {
                            "phone:cloud" => "cloud",
                            "phone:apps" => "apps",
                            _ => "home",
                        };
                        page = 0;
                    }
                    _ if action.starts_with("phone:") || action.starts_with("phone-") => {
                        let st = &state["phone_link"];
                        let req = if action == "phone:notifications" {
                            json!({"op":"notifications","enabled":st["notice_sync"]==false})
                        } else if let Some((i, v)) = action
                            .strip_prefix("phone-app-")
                            .and_then(|s| s.split_once(':'))
                        {
                            json!({"op":"visible","package":st["apps"][i.parse::<usize>()?]["package"],"visible":v=="true"})
                        } else if action == "phone:enable" {
                            json!({"op":"enable","enabled":st["enabled"]!=true})
                        } else {
                            json!({"op":action.trim_start_matches("phone:")})
                        };
                        if request(&broker, "phone_link", req).is_err() {
                            message = "手机互联操作未获接受";
                        }
                    }
                    "mute-toggle" => {
                        let value = state["controls"]["mute"]
                            .as_bool()
                            .context("mute unavailable")?;
                        if request(&broker, "mute", json!(!value)).is_err() {
                            message = "静音设置未获接受";
                        }
                    }
                    _ if action.starts_with("theme:") => {
                        if request(&broker, "preset", json!(&action[6..])).is_err() {
                            message = "天象设置未获接受";
                        }
                    }
                    "back" => {
                        if !previous(tab, &mut page, &mut phone_view)
                            && !pages.pop(&mut tab, &mut page)
                        {
                            continue;
                        }
                        states.clear();
                    }
                    "next" => {
                        page += 1;
                        states.clear();
                    }
                    _ if action.starts_with("tab:")
                        || action.starts_with("go:")
                        || action == "search" =>
                    {
                        let dest = if action == "search" {
                            SEARCH
                        } else {
                            action.split_once(':').unwrap().1.parse()?
                        };
                        ensure!(dest < pages::TITLES.len());
                        confirmation = None;
                        pages.open(&mut tab, &mut page, dest, action.starts_with("tab:"));
                        phone_view = if tab == 4 { "home" } else { "cloud" };
                        agent = zhiwei::Zhiwei::default();
                        if tab == zhiwei::TAB && agent.load(&broker).is_err() {
                            message = "读取知微设置失败";
                        }
                        states.clear();
                    }
                    _ => {
                        if activate(&broker, &action).is_err() {
                            message = "设置未获接受";
                        }
                    }
                }
                // Navigation uses the committed view. A full device probe can block on
                // unavailable session controls. Phone lists fetch just their own page below.
                let local = matches!(
                    action.as_str(),
                    "back" | "next" | "cancel-forget" | "phone:cloud" | "phone:apps"
                );
                if (prior != tab || matches!(action.as_str(), "back" | "next"))
                    && pages.load(&broker, tab, page).is_err()
                {
                    message = "读取设置失败";
                }
                if !local
                    && !handled
                    && matches!(tab, 0..=5 | SPACE | LAYOUT | pages::POWER | pages::INPUT)
                {
                    state = request(&broker, "state", Value::Null)?;
                }
                if tab == 2 {
                    state["bluetooth"] = bluetooth.state.clone();
                }
                if tab == 4 {
                    refresh_phone_page(&broker, &mut state, phone_view, page);
                }
                dirty = true;
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_back_before_their_parent_and_reject_stale_navigation() {
        let mut page = 2;
        let mut view = "apps";
        let saved = route(4, page, view, false, &Value::Null);
        assert_eq!(saved.path, ["phone-apps", "tab-4-page-2"]);
        for expected in [1, 0] {
            assert!(previous(4, &mut page, &mut view));
            assert_eq!((page, view), (expected, "apps"));
            assert!(!route(4, page, view, false, &Value::Null).accepts(&json!({"route":saved})));
        }
        assert!(previous(4, &mut page, &mut view));
        assert_eq!(view, "home");
        assert!(!previous(4, &mut page, &mut view));
        assert!(route(0, 0, view, false, &Value::Null).path.is_empty());
        assert_eq!(route(1, 1, view, true, &Value::Null).path, ["tab-1-page-1"]);
    }

    #[test]
    fn search_and_hardware_use_the_current_profile_only() {
        let mut pages = Pages::default();
        for query in ["neihe", "内核"] {
            assert!(pages.keyboard(&json!({"kind":"text","text":query})));
            let ui = scene(
                &Value::Null,
                SEARCH,
                0,
                "home",
                "",
                None,
                &Default::default(),
                &pages,
            );
            assert!(
                ui.widgets
                    .iter()
                    .any(|w| w.action_id == format!("go:{}", pages::ABOUT))
            );
            pages = Pages::default();
        }
        let hardware = |state: &Value| {
            scene(
                state,
                pages::HARDWARE,
                0,
                "home",
                "",
                None,
                &Default::default(),
                &pages,
            )
            .widgets
            .into_iter()
            .map(|w| w.text)
            .collect::<Vec<_>>()
            .join(" ")
        };
        let missing = hardware(&Value::Null);
        assert!(!missing.contains(" Hz") && !missing.contains(" × ") && !missing.contains("GiB"));
        let shown = hardware(&json!({"device_capability_profile":{
            "eye_viewports_px":[[101,201],[103,203]],"refresh_rate_hz":83.5,"fov_horizontal_deg":61.5,
            "device_name":"private-model"}}));
        assert!(shown.contains("101 × 201") && shown.contains("103 × 203"));
        assert!(
            shown.contains("83.5 Hz")
                && shown.contains("61.5°")
                && !shown.contains("private-model")
        );
    }

    #[test]
    fn saved_themes_can_page_without_emptying_the_preset_row() {
        let state = json!({
            "presets": ["qingkong", "liuxia", "xingye"],
            "saved": ["aether.liuxia", "aether.qingkong", "aether.xingye"],
        });
        let ui = scene(
            &state,
            0,
            1,
            "cloud",
            "",
            None,
            &Default::default(),
            &Pages::default(),
        );
        let actions: Vec<_> = ui.widgets.iter().map(|w| w.action_id.as_str()).collect();
        assert!(actions.contains(&"theme:qingkong"));
        assert!(actions.contains(&"restore:aether.xingye"));
        assert!(!actions.contains(&"restore:aether.liuxia"));
    }

    #[test]
    fn phone_pages_have_valid_scene_ids_and_keep_their_action_names() {
        let state = json!({
            "enabled": true, "connected": true, "paired": true,
            "apps": [{"package": "org.example.notes", "label": "Notes", "visible": true}],
            "files": ["sample.txt"], "app_count": 1, "file_count": 1,
        });
        for (view, expected) in [
            ("home", "phone:unlink"),
            ("apps", "phone:home"),
            ("home", "phone:notifications"),
        ] {
            let mut scene = Scene::new(LOGICAL, SIZE_M, [0., 1.55, -1.65], "world_locked");
            phone_controls(&mut scene, &state, 0, view);
            assert!(
                scene
                    .widgets
                    .iter()
                    .any(|widget| widget.action_id == expected)
            );
            assert!(
                !scene
                    .widgets
                    .iter()
                    .any(|w| w.action_id.starts_with("phone-nav-")
                        || w.action_id == "phone:files"
                        || w.action_id == "phone:send_clipboard")
            );
            assert!(scene.widgets.iter().all(|widget| {
                widget
                    .id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
            }));
        }
    }
}
