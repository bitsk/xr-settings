// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn choices(
    s: &mut Scene,
    key: &str,
    y: f32,
    title: &str,
    active: &Value,
    options: &[(&str, &str)],
) {
    label(
        s,
        &format!("{key}-heading"),
        [LEFT, y, WIDTH, 46.],
        title,
        "taskbar.heading",
    );
    let w = (WIDTH + GAP) / options.len() as f32 - GAP;
    for (i, (id, name)) in options.iter().enumerate() {
        let on = active == *id;
        s.push(
            Widget::button(
                &format!("{key}-{i}"),
                [LEFT + i as f32 * (w + GAP), y + 56., w, 76.],
                name,
                &format!("change:{key}:{id}"),
                if on { "keyboard.active" } else { SHEET },
            )
            .parent(PANEL),
        );
    }
}

fn card(s: &mut Scene, id: &str, y: f32, icon: &str, title: &str, text: &str, action: &str) {
    panel::item(s, id, [LEFT, y, WIDTH, 100.], action, icon, title, text);
}
fn status(s: &mut Scene, id: &str, y: f32, title: &str, text: &str) {
    s.push(Widget::card(id, [LEFT, y, WIDTH, 108.], SHEET).parent(PANEL));
    for (i, (line, style)) in [(title, "taskbar.heading"), (text, "taskbar.caption")]
        .into_iter()
        .enumerate()
    {
        s.push(
            Widget::text(
                &format!("{id}-{i}"),
                [24., 11. + 42. * i as f32, WIDTH - 48., 44.],
                line,
                style,
            )
            .parent(id),
        );
    }
}
const ZONES: [(&str, &str); 6] = [
    ("system", "跟随系统"),
    ("Asia/Shanghai", "中国标准时间"),
    ("UTC", "协调世界时"),
    ("Asia/Tokyo", "东京"),
    ("Europe/London", "伦敦"),
    ("America/New_York", "纽约"),
];

impl Pages {
    pub fn refresh_experience(&mut self, broker: &Path) -> Result<()> {
        self.experience = request(broker, "management", json!({"section":"experience"}))?;
        Ok(())
    }
    pub(super) fn manage(
        &mut self,
        broker: &Path,
        tab: usize,
        field: Option<&str>,
        value: Value,
    ) -> Result<()> {
        let section = match tab {
            DISPLAY | SHORTCUTS => "experience",
            POWER if field.is_none() => "power",
            POWER => "experience",
            INPUT => "input",
            AUDIO => "audio",
            NOTICES => "notifications",
            POLICY => "policy",
            REGIONAL | ZONE => "regional",
            ACCOUNT | GUEST => "account",
            UPDATES => "updates",
            _ => anyhow::bail!("invalid settings section"),
        };
        let mut req = json!({"section":section,"field":field,"value":value});
        if tab == POLICY {
            req["id"] = self.selected["id"].clone();
        }
        let data = request(broker, "management", req)?;
        if section == "experience" {
            self.experience = data;
        } else {
            self.managed = data;
            if field.is_some() && section == "regional" {
                self.refresh_experience(broker)?;
            }
        }
        Ok(())
    }
    pub fn installing(&self) -> bool {
        self.managed["status"] == "installing"
    }
    pub fn distance(&self) -> f32 {
        match self.experience["distance"].as_str() {
            Some("near") => 1.45,
            Some("far") => 1.95,
            _ => xr_spatial_kit::controls::DISTANCE_M,
        }
    }
    pub fn apply_type(&self, s: &mut Scene) {
        let style = match self.experience["font"].as_str() {
            Some("large") => "taskbar.heading",
            Some("small") => "taskbar.tile-title",
            _ => return,
        };
        for w in &mut s.widgets {
            if w.kind == xr_spatial_kit::Kind::Text && w.style_id == "text.primary" {
                w.style_id = style.into();
            }
        }
    }
    pub(super) fn management_page(
        &self,
        s: &mut Scene,
        tab: usize,
        page: usize,
        state: &Value,
    ) -> bool {
        let p = &self.experience;
        let d = &self.managed;
        if d.is_null() && !matches!(tab, DISPLAY | SHORTCUTS | POWER | RESET | CONFIRM) {
            note(s, TOP, "当前会话无法读取此项设置");
            return false;
        }
        match tab {
            DISPLAY => {
                choices(
                    s,
                    "font",
                    TOP,
                    "界面字号",
                    &p["font"],
                    &[("small", "小"), ("standard", "标准"), ("large", "大")],
                );
                choices(
                    s,
                    "distance",
                    268.,
                    "设置窗口距离",
                    &p["distance"],
                    &[
                        ("near", "近  ·  1.45 m"),
                        ("standard", "标准  ·  1.65 m"),
                        ("far", "远  ·  1.95 m"),
                    ],
                );
                choices(
                    s,
                    "motion",
                    436.,
                    "桌面应用动效",
                    &p["motion"],
                    &[("normal", "正常"), ("reduced", "减少动效")],
                );
                note(
                    s,
                    596.,
                    "窗口距离下次打开时生效。动效选项适用于支持的桌面应用。",
                );
            }
            SHORTCUTS => {
                note(s, TOP, "选择「我的设备」首页展示的四个常用入口");
                for (i, (id, title, desc, icon)) in [
                    (
                        "work",
                        "日常",
                        "空间布局、应用管理、知微助手、灵犀跨端",
                        "windows",
                    ),
                    (
                        "media",
                        "影音",
                        "音频设备、默认应用、显示与阅读、灵犀跨端",
                        "phone",
                    ),
                    (
                        "system",
                        "系统",
                        "电源与休眠、用户账户、语言与时间、系统更新",
                        "layers",
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    let caption = if p["shortcut"] == id {
                        format!("{title}    ✓ 已选用")
                    } else {
                        title.into()
                    };
                    card(
                        s,
                        &format!("shortcuts-{i}"),
                        168. + i as f32 * 126.,
                        icon,
                        &caption,
                        desc,
                        &format!("change:shortcut:{id}"),
                    );
                }
            }
            INPUT => {
                if d["input"].is_string() {
                    let options = [("auto", "自动"), ("controllers", "手柄"), ("hands", "手势")];
                    choices(
                        s,
                        "input",
                        TOP,
                        "首选输入方式",
                        &d["input"],
                        &options[..if d["hands"] == true { 3 } else { 2 }],
                    );
                } else {
                    status(
                        s,
                        "input-unavailable",
                        TOP,
                        "首选输入方式",
                        "此会话没有接入实体输入服务",
                    );
                }
                if d["ime"].as_str().is_some_and(|v| !v.is_empty()) {
                    choices(
                        s,
                        "ime",
                        274.,
                        "空间键盘输入法",
                        &d["ime"],
                        &[("pinyin", "中文拼音"), ("keyboard-us", "英文键盘")],
                    );
                } else {
                    status(
                        s,
                        "ime-unavailable",
                        274.,
                        "空间键盘",
                        "当前会话未连接输入法服务",
                    );
                }
                for (i, (key, title)) in [("passthrough", "实景透视"), ("double_tap", "双敲透视")]
                    .into_iter()
                    .enumerate()
                {
                    toggle(
                        s,
                        452. + i as f32 * 92.,
                        title,
                        key,
                        &state["controls"][key],
                    );
                }
            }
            AUDIO => {
                let devices: Vec<_> = [("sink", "播放"), ("source", "录音")]
                    .into_iter()
                    .flat_map(|(key, title)| {
                        d[key]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .enumerate()
                            .map(move |(i, item)| (key, title, i, item))
                    })
                    .collect();
                if devices.is_empty() {
                    status(
                        s,
                        "audio-empty",
                        TOP,
                        "音频设备",
                        "当前会话未连接桌面音频服务",
                    );
                }
                for (n, (key, title, i, item)) in devices.iter().skip(page * 4).take(4).enumerate()
                {
                    panel::detail_row(
                        s,
                        n,
                        TOP + n as f32 * 108.,
                        title,
                        fact(&item["name"]),
                        if item["active"] == true {
                            "当前设备"
                        } else {
                            "切换"
                        },
                        &format!("change:{key}:{i}"),
                    );
                }
                if let Some(muted) = d["mic"].as_bool() {
                    row(
                        s,
                        4,
                        TOP + devices.len().saturating_sub(page * 4).min(4) as f32 * 108. + 16.,
                        "麦克风静音",
                        if muted { "已静音" } else { "未静音" },
                        &format!("change:mic:{}", !muted),
                    );
                }
                return devices.len() > (page + 1) * 4;
            }
            NOTICES => {
                if let Some(banners) = d["banners"].as_bool() {
                    row(
                        s,
                        0,
                        TOP,
                        "免打扰",
                        if banners { "已关闭" } else { "已开启" },
                        &format!("change:banners:{}", !banners),
                    );
                }
                card(
                    s,
                    "notice-apps",
                    208.,
                    "apps",
                    "按应用设置通知",
                    "选择应用，进入「权限与应用数据」",
                    "go:17",
                );
                card(
                    s,
                    "notice-phone",
                    326.,
                    "phone",
                    "手机通知同步",
                    "设置关联手机的消息同步",
                    "go:4",
                );
                note(
                    s,
                    480.,
                    "免打扰控制桌面横幅，应用授权仅影响通过系统门户发送的通知。",
                );
            }
            POLICY => {
                note(
                    s,
                    TOP,
                    &format!(
                        "{}   ·   门户授权仅对使用系统门户的应用生效",
                        short(fact(&self.selected["name"]), 22)
                    ),
                );
                for (i, (key, name)) in [
                    ("notifications", "通知"),
                    ("microphone", "麦克风"),
                    ("camera", "相机"),
                ]
                .into_iter()
                .enumerate()
                {
                    let v = &d["permissions"][key];
                    let top = 156. + i as f32 * 99.;
                    if !matches!(v.as_str(), Some("yes" | "no" | "ask")) {
                        label(
                            s,
                            &format!("no-{key}"),
                            [LEFT + 24., top, WIDTH - 48., 82.],
                            &format!("{name}   ·   当前会话未提供门户服务"),
                            "text.secondary",
                        );
                        continue;
                    }
                    label(
                        s,
                        &format!("perm-{key}"),
                        [LEFT + 24., top, 250., 80.],
                        name,
                        "text.primary",
                    );
                    for (n, (choice, title)) in
                        [("ask", "系统默认"), ("yes", "允许"), ("no", "拒绝")]
                            .into_iter()
                            .enumerate()
                    {
                        let selected = v == choice;
                        s.push(
                            Widget::button(
                                &format!("{key}-{n}"),
                                [LEFT + 276. + n as f32 * 204., top, 192., 76.],
                                title,
                                &format!("change:{key}:{choice}"),
                                if selected { "keyboard.active" } else { SHEET },
                            )
                            .parent(PANEL),
                        );
                    }
                }
                if d["cache"].as_u64().is_some_and(|v| v > 0) {
                    row(
                        s,
                        3,
                        453.,
                        "清除应用缓存",
                        &capacity(&d["cache"]),
                        "prepare:cache",
                    );
                } else {
                    label(
                        s,
                        "no-cache",
                        [LEFT + 24., 453., WIDTH - 48., 82.],
                        if d["cache"].is_number() {
                            "没有可单独清除的缓存"
                        } else {
                            "暂时无法统计缓存"
                        },
                        "text.secondary",
                    );
                }
                if let Some(source) = d["removal"].as_str() {
                    row(
                        s,
                        4,
                        552.,
                        if matches!(source, "flatpak" | "bundle") {
                            "卸载用户应用"
                        } else {
                            "移除用户快捷方式"
                        },
                        "查看范围",
                        "prepare:remove",
                    );
                } else {
                    label(
                        s,
                        "protected",
                        [LEFT + 24., 552., WIDTH - 48., 82.],
                        "系统安装的应用受保护",
                        "text.secondary",
                    );
                }
            }
            REGIONAL => {
                status(
                    s,
                    "current-time",
                    TOP,
                    fact(&d["now"]),
                    &format!(
                        "{}    ·    {}",
                        fact(&d["zone_name"]),
                        match d["network_time"].as_str() {
                            Some("yes") => "自动校时已开启",
                            Some("no") => "自动校时已关闭",
                            _ => "系统时间",
                        }
                    ),
                );
                choices(
                    s,
                    "language",
                    234.,
                    "新应用的首选语言（需应用支持）",
                    &p["language"],
                    &[
                        ("system", "跟随系统"),
                        ("zh_CN", "简体中文"),
                        ("en_US", "English"),
                    ],
                );
                choices(
                    s,
                    "clock",
                    388.,
                    "时间格式",
                    &p["clock"],
                    &[("24h", "24 小时"), ("12h", "12 小时")],
                );
                row(
                    s,
                    0,
                    548.,
                    "应用时区",
                    ZONES
                        .iter()
                        .find(|(id, _)| p["zone"] == *id)
                        .map_or("系统", |v| v.1),
                    "go:35",
                );
            }
            ZONE => {
                if page == 1 {
                    if let Some(enabled) = d["network_time"].as_str() {
                        row(
                            s,
                            0,
                            TOP,
                            "自动校时",
                            if enabled == "yes" {
                                "已开启"
                            } else {
                                "已关闭"
                            },
                            if enabled == "yes" {
                                "change:ntp:false"
                            } else {
                                "change:ntp:true"
                            },
                        );
                        note(s, 220., "使用系统时间同步服务。更改此项需要系统授权。");
                    }
                    return false;
                }
                for (i, (id, name)) in ZONES.iter().enumerate() {
                    row(
                        s,
                        i,
                        TOP + i as f32 * 91.,
                        name,
                        if p["zone"] == *id { "已选用" } else { "" },
                        &format!("change:zone:{id}"),
                    );
                }
                return d["network_time"].is_string();
            }
            POWER => {
                choices(
                    s,
                    "idle",
                    TOP,
                    "桌面闲置时间",
                    &p["idle"],
                    &[
                        ("off", "从不"),
                        ("2", "2 分钟"),
                        ("5", "5 分钟"),
                        ("15", "15 分钟"),
                    ],
                );
                note(
                    s,
                    266.,
                    "到时自动关闭闲置的设置窗口。系统休眠由当前电源服务控制。",
                );
                toggle(
                    s,
                    348.,
                    "节能模式",
                    "power_saver",
                    &state["controls"]["power_saver"],
                );
                if !state["controls"]["power_saver"].is_boolean() {
                    status(
                        s,
                        "power-unavailable",
                        348.,
                        "节能模式",
                        "当前没有可用的电源策略服务",
                    );
                }
                if d["suspend"] == true {
                    card(
                        s,
                        "suspend",
                        482.,
                        "layers",
                        "立即休眠",
                        "暂停当前会话，唤醒后继续使用",
                        "prepare:suspend",
                    );
                }
            }
            ACCOUNT => {
                let uid = d["uid"].to_string();
                panel::facts(
                    s,
                    TOP,
                    82.,
                    [
                        ("当前用户", fact(&d["user"])),
                        ("用户编号", &uid),
                        (
                            "主目录",
                            if d["private"] == true {
                                "限制其他用户访问"
                            } else {
                                "按系统权限访问"
                            },
                        ),
                    ]
                    .into_iter(),
                );
                card(
                    s,
                    "guest",
                    394.,
                    "apps",
                    "访客空间",
                    "临时应用窗口与独立文件空间",
                    "go:31",
                );
                note(s, 536., "桌面偏好、默认应用与自启动分别保存到当前账户。");
            }
            GUEST => {
                let running = d["running"] == true;
                status(
                    s,
                    "guest-state",
                    TOP,
                    if running {
                        "访客窗口已打开"
                    } else {
                        "临时访客窗口"
                    },
                    "在独立的临时主目录中使用文本编辑器，退出后丢弃临时文件。",
                );
                panel::facts(
                    s,
                    232.,
                    68.,
                    [
                        ("个人主目录", "不可访问"),
                        ("网络与账户总线", "隔离"),
                        ("显示与剪贴板", "与当前桌面共享"),
                    ]
                    .into_iter(),
                );
                if d["guest"] == true {
                    card(
                        s,
                        "guest-action",
                        482.,
                        "apps",
                        if running {
                            "结束访客窗口"
                        } else {
                            "打开访客窗口"
                        },
                        "只隔离访客应用，桌面仍由当前用户控制",
                        if running {
                            "prepare:stop"
                        } else {
                            "change:start:true"
                        },
                    );
                } else {
                    note(s, 500., "当前系统未安装访客隔离工具或编辑器");
                }
            }
            UPDATES => {
                let phase = fact(&d["status"]);
                let desc = match phase {
                    "idle" => "检查本机更新介质和已配置的签名密钥".to_owned(),
                    "checked" => format!(
                        "已核对 {} 个已装包，介质中有 {} 个新版本",
                        d["checked"], d["count"]
                    ),
                    "no_key" => "当前设备未配置 XR 更新源的可信密钥".into(),
                    "no_media" => "未找到已挂载的 XR 更新介质".into(),
                    "ready" => format!("已验证系统映像 {}", fact(&d["version"])),
                    "staged" => "已写入备用系统，重启后生效".into(),
                    "installing" => "正在安装到备用系统，请保持供电".into(),
                    _ => "校验或安装未通过，请检查更新介质".into(),
                };
                status(
                    s,
                    "update-state",
                    TOP,
                    if phase == "checked" {
                        "更新目录签名有效"
                    } else {
                        "openKylin XR"
                    },
                    &desc,
                );
                if !matches!(phase, "staged" | "installing") {
                    card(
                        s,
                        "update-check",
                        240.,
                        "layers",
                        "检查更新",
                        "验证本机更新目录与软件包完整性",
                        "change:check:true",
                    );
                    if phase == "ready" {
                        card(
                            s,
                            "update-install",
                            360.,
                            "drive",
                            "安装系统更新",
                            "保留当前可启动系统",
                            "prepare:install",
                        );
                    } else {
                        note(s, 384., "安装整机更新需要签名映像和可恢复的备用系统。");
                    }
                }
                if let Some(items) = d["packages"].as_array() {
                    for (i, item) in items.iter().skip(page * 3).take(3).enumerate() {
                        label(
                            s,
                            &format!("upgrade-{i}"),
                            [LEFT, 454. + i as f32 * 54., WIDTH, 48.],
                            &short(&pair(&item["name"], &item["version"]), 56),
                            "text.primary",
                        );
                    }
                    return items.len() > (page + 1) * 3;
                }
            }
            RESET => {
                for (i, (op, title, desc, icon)) in [
                    (
                        "preferences",
                        "还原使用偏好",
                        "字号、动效、闲置时间、语言、时区与快捷项",
                        "layers",
                    ),
                    (
                        "layout",
                        "重置桌面布局",
                        "恢复窗口大小、设置距离与固定任务栏",
                        "windows",
                    ),
                    (
                        "personal",
                        "清除空间设置个人数据",
                        "移除当前用户的偏好、主题、启动项和助手凭据",
                        "drive",
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    card(
                        s,
                        &format!("reset-{i}"),
                        TOP + 124. * i as f32,
                        icon,
                        title,
                        desc,
                        &format!("prepare:{op}"),
                    );
                }
                note(
                    s,
                    506.,
                    "不会清除用户文档、其他应用数据、硬件标定或手柄配对。",
                );
            }
            CONFIRM => {
                let (title, desc) = match self.operation.as_str() {
                    "suspend" => ("立即休眠？", "请先保存正在编辑的内容。".into()),
                    "preferences" => (
                        "还原使用偏好？",
                        "将恢复默认显示与地区偏好，保留窗口布局和应用数据。".into(),
                    ),
                    "layout" => (
                        "重置桌面布局？",
                        "新窗口恢复标准大小，设置距离恢复标准，任务栏固定。".into(),
                    ),
                    "personal" => (
                        "清除空间设置个人数据？",
                        format!(
                            "将清除 {} 项个人设置和助手数据。无法撤销。",
                            self.confirm["count"]
                        ),
                    ),
                    "stop" => (
                        "结束访客窗口？",
                        "关闭访客编辑器并丢弃未保存的内容和临时文件。".into(),
                    ),
                    "cache" => (
                        "清除缓存？",
                        format!(
                            "{}  ·  释放 {}，保留个人文件。",
                            short(fact(&self.selected["name"]), 20),
                            capacity(&d["cache"])
                        ),
                    ),
                    "remove" if matches!(d["removal"].as_str(), Some("flatpak" | "bundle")) => (
                        "卸载此应用？",
                        format!(
                            "{}  ·  保留用户文件。",
                            short(fact(&self.selected["name"]), 26)
                        ),
                    ),
                    "remove" => (
                        "移除快捷方式？",
                        "只移除个人启动项，保留程序和文档。".into(),
                    ),
                    "install" => (
                        "安装系统更新？",
                        "将更新写入备用系统。安装期间请保持供电。".into(),
                    ),
                    _ => return false,
                };
                status(s, "impact", 160., title, &desc);
                note(s, 300., "确认在 30 秒后过期。返回可取消操作。");
                for (i, (text, action)) in [("取消", "back"), ("确认执行", "execute")]
                    .into_iter()
                    .enumerate()
                {
                    s.push(
                        Widget::button(
                            &format!("confirm-{i}"),
                            [LEFT + i as f32 * (HALF + GAP), 400., HALF, 84.],
                            text,
                            action,
                            if i == 0 { "keyboard.active" } else { SHEET },
                        )
                        .parent(PANEL),
                    );
                }
            }
            _ => {}
        }
        false
    }
}
