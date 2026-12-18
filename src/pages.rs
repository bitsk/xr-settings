// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
    PANEL, label,
    panel::{self, GAP, HALF, LEFT, SHEET, TOP, WIDTH},
    request, toggle,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::Path;
use xr_spatial_kit::{Scene, Widget, controls::pill};

pub const HOME: usize = 7;
pub const SPACE: usize = 8;
pub const NETWORK: usize = 9;
pub const APPS: usize = 10;
pub const SYSTEM: usize = 11;
pub const ABOUT: usize = 12;
pub const HARDWARE: usize = 13;
pub const VERSIONS: usize = 14;
pub const LAYOUT: usize = 15;
pub const STORAGE: usize = 16;
pub const LIST: usize = 17;
pub const DETAIL: usize = 18;
pub const DEFAULTS: usize = 19;
pub const CHOOSER: usize = 20;
pub const SEARCH: usize = 21;
pub const DISPLAY: usize = 22;
pub const SHORTCUTS: usize = 23;
pub const INPUT: usize = 24;
pub const AUDIO: usize = 25;
pub const NOTICES: usize = 26;
pub const POLICY: usize = 27;
pub const REGIONAL: usize = 28;
pub const POWER: usize = 29;
pub const ACCOUNT: usize = 30;
pub const GUEST: usize = 31;
pub const UPDATES: usize = 32;
pub const RESET: usize = 33;
pub const CONFIRM: usize = 34;
pub const ZONE: usize = 35;
pub const RAIL: [(usize, &str); 7] = [
    (HOME, "xr-settings-visor-symbolic"),
    (SPACE, "xr-settings-windows-symbolic"),
    (NETWORK, "xr-settings-network-symbolic"),
    (1, "xr-settings-input-symbolic"),
    (3, "xr-settings-audio-symbolic"),
    (APPS, "xr-settings-apps-symbolic"),
    (SYSTEM, "xr-settings-system-symbolic"),
];
// Indexes 0 through 6 also serve the original deep links.
pub const TITLES: [&str; 36] = [
    "天象与外观",
    "手柄与输入",
    "无线网络与蓝牙",
    "声音与通知",
    "灵犀跨端",
    "窗口快照权限",
    "知微助手",
    "我的设备",
    "空间与显示",
    "网络与连接",
    "应用与权限",
    "系统",
    "关于本机",
    "硬件信息",
    "组件版本",
    "空间布局",
    "存储空间",
    "应用管理",
    "应用详情",
    "默认应用",
    "选择应用",
    "搜索设置",
    "显示与阅读",
    "首页快捷项",
    "输入偏好",
    "音频设备",
    "通知管理",
    "权限与应用数据",
    "语言与时间",
    "电源与休眠",
    "用户账户",
    "访客空间",
    "系统更新",
    "还原与清除",
    "确认操作",
    "时区",
];
const SEARCH_INDEX: &[(usize, &str)] = &[
    (
        ABOUT,
        "系统版本 代号 基础发行版 内核 guanyubenji banben neihe openkylin xr linux",
    ),
    (
        HARDWARE,
        "内存 架构 分辨率 刷新率 视场角 yingjian neicun fenbianlv shuaxinlv cpu ram hz",
    ),
    (VERSIONS, "桌面 会话 服务 协议 zujian banben fuwu"),
    (STORAGE, "容量 文件 下载 可用空间 cunchu kongjian wenjian"),
    (LAYOUT, "窗口 大小 任务栏 跟随 固定 buju chuangkou renwulan"),
    (0, "主题 壁纸 皮肤 tianxiang waiguan zhuti bizhi"),
    (SPACE, "亮度 空间 显示 liangdu xianshi"),
    (2, "wifi wi-fi wlan 蓝牙 lanya wangluo bluetooth"),
    (4, "手机 互联 安卓 通知 lingxi shouji"),
    (1, "配对 振动 shoubing peidui wivrn"),
    (3, "音量 静音 通知 shengyin yinliang tongzhi"),
    (LIST, "启动 登录 自启 yingyong guanli zidong"),
    (DEFAULTS, "浏览器 音乐 视频 图片 PDF moren liulanqi"),
    (5, "隐私 权限 yin si yinsi quanxian"),
    (6, "智能 助手 模型 zhiwei zhushou ai"),
    (SYSTEM, "系统 xitong"),
    (DISPLAY, "字号 字体 动效 距离 zihao juli dongxiao"),
    (SHORTCUTS, "常用 kuai jie kuaijie"),
    (INPUT, "输入法 拼音 手势 手柄 shuru shoushi pinyin"),
    (AUDIO, "声音 麦克风 扬声器 输入 输出 yinpin maikefeng"),
    (NOTICES, "免打扰 通知 tongzhi miandarao"),
    (LIST, "卸载 缓存 应用权限 huancun xiezai"),
    (POWER, "节能 电源 休眠 xiumian dianyuan"),
    (REGIONAL, "语言 地区 时间 日期 时区 riqi shijian yuyan"),
    (ACCOUNT, "账户 用户 zhanghu yonghu"),
    (GUEST, "访客 隔离 fangke"),
    (UPDATES, "升级 签名 gengxin shengji"),
    (RESET, "还原 重置 清除 chongzhi huanyuan"),
];
const TYPES: [(&str, &str); 5] = [
    ("web", "网页链接 · HTTPS"),
    ("video", "视频 · MP4"),
    ("audio", "音乐 · MP3"),
    ("image", "图片 · JPEG"),
    ("pdf", "文档 · PDF"),
];

#[derive(Default)]
pub struct Pages {
    pub history: Vec<(usize, usize)>,
    query: String,
    info: Value,
    versions: Value,
    preferences: Value,
    catalog: Value,
    handlers: Vec<Value>,
    selected: Value,
    category: usize,
    storage: Value,
    pub experience: Value,
    managed: Value,
    confirm: Value,
    operation: String,
    pub completed: bool,
}

fn short(s: &str, width: usize) -> String {
    let mut n = 0;
    let mut out = String::new();
    for c in s.chars().filter(|c| !c.is_control()) {
        n += if c.is_ascii() { 1 } else { 2 };
        if n > width {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}
fn fact(v: &Value) -> &str {
    v.as_str().filter(|s| !s.is_empty()).unwrap_or("未提供")
}
fn capacity(v: &Value) -> String {
    let Some(n) = v.as_u64() else {
        return "未提供".into();
    };
    let mut x = n as f64;
    for unit in ["B", "KiB", "MiB", "GiB", "TiB"] {
        if x < 1024. || unit == "TiB" {
            return format!("{x:.1} {unit}");
        }
        x /= 1024.;
    }
    unreachable!()
}
fn pair(a: &Value, b: &Value) -> String {
    [a, b]
        .into_iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" ")
}
pub(super) fn row(s: &mut Scene, i: usize, y: f32, title: &str, value: &str, action: &str) {
    let id = format!("row-{i}");
    s.push(Widget::button(&id, [LEFT, y, WIDTH, 82.], "", action, SHEET).parent(PANEL));
    let width = if value.is_empty() {
        WIDTH - 90.
    } else {
        WIDTH - 310.
    };
    s.push(
        Widget::text(
            &format!("{id}-title"),
            [28., 0., width, 82.],
            title,
            "text.primary",
        )
        .parent(&id),
    );
    if !value.is_empty() {
        s.push(
            Widget::text(
                &format!("{id}-value"),
                [WIDTH - 260., 0., 200., 82.],
                value,
                "taskbar.caption",
            )
            .parent(&id),
        );
    }
    panel::arrow(s, &id, WIDTH, 82.);
}

fn link(s: &mut Scene, i: usize, id: usize, subtitle: &str) {
    let badge = match id {
        LAYOUT | 0 => "windows",
        6 => "assistant",
        2 | 4 => "phone",
        ABOUT => "visor",
        STORAGE => "drive",
        LIST => "apps",
        _ => "layers",
    };
    panel::item(
        s,
        &format!("row-{i}"),
        [LEFT, TOP + i as f32 * 122., WIDTH, 106.],
        &format!("go:{id}"),
        badge,
        TITLES[id],
        subtitle,
    );
}

pub(super) fn note(s: &mut Scene, y: f32, text: &str) {
    label(
        s,
        "page-note",
        [LEFT, y, WIDTH, 46.],
        text,
        "text.secondary",
    );
}

#[path = "management.rs"]
mod management;

impl Pages {
    pub fn group(&self, tab: usize) -> usize {
        self.history
            .first()
            .map(|t| t.0)
            .unwrap_or_else(|| match tab {
                0 | LAYOUT => SPACE,
                2 | 4 => NETWORK,
                5 | LIST | DETAIL | DEFAULTS | CHOOSER => APPS,
                ABOUT | HARDWARE | VERSIONS | STORAGE | 6 => SYSTEM,
                _ => tab,
            })
    }
    pub fn open(&mut self, tab: &mut usize, page: &mut usize, dest: usize, root: bool) {
        if root {
            self.history.clear();
        } else {
            self.history.push((*tab, *page));
        }
        if dest == SEARCH {
            self.query.clear();
        }
        (*tab, *page) = (dest, 0);
    }
    pub fn pop(&mut self, tab: &mut usize, page: &mut usize) -> bool {
        if let Some(parent) = self.history.pop() {
            (*tab, *page) = parent;
            true
        } else {
            false
        }
    }
    pub fn wireless(&self) -> bool {
        self.info["wireless"] == true
    }
    pub fn scanning(&self) -> bool {
        self.storage["pending"] == true
    }
    pub fn poll(&mut self, broker: &Path) -> Result<()> {
        self.storage = Value::Null;
        self.storage = request(broker, "storage", json!("poll"))?;
        Ok(())
    }
    pub fn load(&mut self, broker: &Path, tab: usize, page: usize) -> Result<()> {
        let (slot, cmd, val) = match tab {
            DISPLAY | SHORTCUTS | RESET | CONFIRM => return Ok(()),
            POWER | INPUT | AUDIO | NOTICES | POLICY | REGIONAL | ZONE | ACCOUNT | GUEST
            | UPDATES => {
                self.managed = Value::Null;
                self.manage(broker, tab, None, Value::Null)?;
                return Ok(());
            }
            HOME | ABOUT | HARDWARE | STORAGE => (&mut self.info, "overview", Value::Null),
            VERSIONS => (&mut self.versions, "versions", Value::Null),
            DEFAULTS => {
                self.handlers.clear();
                for (kind, _) in TYPES {
                    self.handlers
                        .push(request(broker, "applications", json!({"type":kind}))?);
                }
                return Ok(());
            }
            LIST => (&mut self.catalog, "applications", json!({"page":page})),
            CHOOSER => (
                &mut self.catalog,
                "applications",
                json!({"page":page,"type":TYPES[self.category].0}),
            ),
            LAYOUT => (&mut self.preferences, "preferences", Value::Null),
            _ => return Ok(()),
        };
        *slot = Value::Null;
        *slot = request(broker, cmd, val)?;
        Ok(())
    }
    pub fn action(
        &mut self,
        broker: &Path,
        tab: &mut usize,
        page: &mut usize,
        action: &str,
    ) -> Result<bool> {
        let (cmd, arg) = action.split_once(':').unwrap_or((action, ""));
        match cmd {
            "change" => {
                let (field, value) = arg.split_once(':').context("missing choice")?;
                let value = match value {
                    "true" => json!(true),
                    "false" => json!(false),
                    _ if matches!(field, "source" | "sink") => {
                        self.managed[field][value.parse::<usize>()?]["id"].clone()
                    }
                    _ => json!(value),
                };
                self.manage(broker, *tab, Some(field), value)?;
            }
            "prepare" => {
                self.confirm = request(
                    broker,
                    "management",
                    json!({"section":"prepare","field":arg,"id":self.selected["id"]}),
                )?;
                self.operation = arg.to_owned();
                self.open(tab, page, CONFIRM, false);
            }
            "execute" if *tab == CONFIRM => {
                let token = self.confirm["token"].take();
                let result = request(
                    broker,
                    "management",
                    json!({"section":"confirm","value":token}),
                )?;
                ensure!(result["done"] == self.operation);
                self.completed = true;
                self.pop(tab, page);
                if self.operation == "remove" {
                    self.pop(tab, page);
                    self.pop(tab, page);
                    *page = 0;
                }
                self.refresh_experience(broker)?;
            }
            "entry" if *tab == SEARCH => {}
            "clear-search" => {
                self.query.clear();
                *page = 0;
            }
            "scan" => {
                self.storage = request(broker, "storage", json!("start"))?;
            }
            "size" => {
                self.preferences = request(broker, "preferences", json!({"size":arg}))?;
            }
            "mime" => {
                self.category = arg.parse()?;
                ensure!(self.category < TYPES.len());
                self.open(tab, page, CHOOSER, false);
            }
            "app" => {
                let id = self.catalog["items"][arg.parse::<usize>()?]["id"]
                    .as_str()
                    .context("application unavailable")?;
                if *tab == CHOOSER {
                    self.catalog = request(
                        broker,
                        "applications",
                        json!({"type":TYPES[self.category].0,"id":id,"set":true,"page":*page}),
                    )?;
                } else {
                    self.selected = request(broker, "applications", json!({"id":id}))?;
                    self.open(tab, page, DETAIL, false);
                }
            }
            "startup" => {
                let id = self.selected["id"]
                    .as_str()
                    .context("application unavailable")?;
                let prefs = request(
                    broker,
                    "preferences",
                    json!({"id":id,"start":arg.parse::<bool>()?}),
                )?;
                self.selected["start"] = json!(
                    prefs["startup"]
                        .as_array()
                        .is_some_and(|entries| entries.iter().any(|v| v == id))
                );
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub fn keyboard(&mut self, event: &Value) -> bool {
        if event["kind"] == "text" {
            if let Some(text) = event["text"].as_str() {
                self.query.extend(
                    text.chars()
                        .filter(|c| !c.is_control())
                        .take(32usize.saturating_sub(self.query.chars().count())),
                );
                return true;
            }
        } else if event["pressed"] == true
            && let Some(code) = event["keycode"].as_u64()
        {
            if code == 14 {
                return self.query.pop().is_some();
            }
            if self.query.chars().count() < 32 {
                for (base, keys) in [
                    (2, "1234567890-"),
                    (16, "qwertyuiop"),
                    (30, "asdfghjkl"),
                    (44, "zxcvbnm"),
                ] {
                    if let Some(&c) = keys.as_bytes().get(code.wrapping_sub(base) as usize) {
                        self.query.push(c as char);
                        return true;
                    }
                }
            }
        }
        false
    }
    fn home(&self, s: &mut Scene) {
        let d = &self.info;
        let name = pair(&d["name"], &d["version"]);
        let base = pair(&d["distribution"], &d["distribution_version"]);
        s.push(
            Widget::button("system-card", [LEFT, TOP, WIDTH, 184.], "", "go:12", SHEET)
                .parent(PANEL),
        );
        s.push(
            Widget::icon(
                "headset",
                [WIDTH - 476., 0., 476., 184.],
                "xr-settings-visor",
                "text.primary",
            )
            .parent("system-card"),
        );
        for (id, y, height, title, style) in [
            (
                "release",
                12.,
                54.,
                if name.is_empty() {
                    "关于本机".into()
                } else {
                    name
                },
                "taskbar.clock",
            ),
            (
                "codename",
                67.,
                34.,
                fact(&d["codename"]).to_owned(),
                "taskbar.heading",
            ),
            (
                "kernel",
                104.,
                32.,
                [
                    Some(base),
                    d["kernel"].as_str().map(|v| format!("Linux {v}")),
                ]
                .into_iter()
                .flatten()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("     "),
                "taskbar.caption",
            ),
            (
                "more",
                140.,
                32.,
                "关于本机与组件版本   ↗".into(),
                "taskbar.caption",
            ),
        ] {
            s.push(
                Widget::text(id, [30., y, WIDTH - 354., height], &title, style)
                    .parent("system-card"),
            );
        }
        let fs = &d["storage"];
        s.push(
            Widget::button(
                "storage-card",
                [LEFT, 300., WIDTH, 120.],
                "",
                "go:16",
                SHEET,
            )
            .parent(PANEL),
        );
        s.push(
            Widget::text(
                "storage-title",
                [28., 10., 248., 40.],
                "存储空间",
                "taskbar.heading",
            )
            .parent("storage-card"),
        );
        let summary = if fs.is_object() {
            format!(
                "已用 {}  /  {}",
                capacity(&fs["used"]),
                capacity(&fs["total"])
            )
        } else {
            "未提供".into()
        };
        s.push(
            Widget::text(
                "storage-usage",
                [WIDTH - 382., 10., 324., 40.],
                &summary,
                "taskbar.status",
            )
            .parent("storage-card"),
        );
        panel::arrow(s, "storage-card", WIDTH, 60.);
        if let (Some(used), Some(total)) = (fs["used"].as_f64(), fs["total"].as_f64())
            && total > 0.
        {
            let w = WIDTH - 56.;
            // A Card occludes its parent in a flattened Direct panel. The
            // entire capacity summary, including the meter, is one button.
            s.push(
                Widget::icon(
                    "track",
                    [28., 56., w, 14.],
                    "xr-settings-capacity-track",
                    "text.primary",
                )
                .parent("storage-card"),
            );
            if used > 0. {
                s.push(
                    Widget::icon(
                        "usage",
                        [
                            28.,
                            56.,
                            (w as f64 * used / total).clamp(1., w as f64) as f32,
                            14.,
                        ],
                        "xr-settings-capacity-used",
                        "text.primary",
                    )
                    .parent("storage-card"),
                );
            }
            s.push(
                Widget::text(
                    "available",
                    [28., 76., w, 34.],
                    &format!("可用 {}", capacity(&fs["available"])),
                    "taskbar.caption",
                )
                .parent("storage-card"),
            );
        }
        let shortcuts = match self.experience["shortcut"].as_str() {
            Some("media") => [
                (AUDIO, "layers", "播放与录音设备"),
                (DEFAULTS, "apps", "媒体与网页"),
                (DISPLAY, "windows", "字号与观看距离"),
                (4, "phone", "手机互联与远程安卓"),
            ],
            Some("system") => [
                (POWER, "drive", "节能与闲置时间"),
                (ACCOUNT, "visor", "用户与访客"),
                (REGIONAL, "layers", "日期与时区"),
                (UPDATES, "apps", "检查系统版本"),
            ],
            _ => [
                (LAYOUT, "windows", "窗口大小与任务栏"),
                (LIST, "apps", "应用详情与登录时启动"),
                (6, "assistant", "模型与偏好"),
                (4, "phone", "手机互联与远程安卓"),
            ],
        };
        for (i, (dest, icon, sub)) in shortcuts.into_iter().enumerate() {
            panel::item(
                s,
                &format!("shortcut-{i}"),
                [
                    LEFT + (i % 2) as f32 * (HALF + GAP),
                    436. + (i / 2) as f32 * 122.,
                    HALF,
                    106.,
                ],
                &format!("go:{dest}"),
                icon,
                TITLES[dest],
                sub,
            );
        }
    }
    pub fn render(&self, s: &mut Scene, tab: usize, page: usize, state: &Value) -> bool {
        let info = &self.info;
        match tab {
            HOME => self.home(s),
            SPACE => {
                link(s, 0, 0, "天象、外观与助手形象");
                link(s, 1, LAYOUT, "窗口大小与任务栏");
                row(s, 2, 344., "显示与阅读", "字号与距离", "go:22");
                row(s, 3, 438., "首页快捷项", "常用入口", "go:23");
                if let Some(level) = state["levels"]["brightness"].as_u64() {
                    label(
                        s,
                        "light",
                        [LEFT, 546., 480., 70.],
                        &format!("屏幕亮度   {level}%"),
                        "text.primary",
                    );
                    for (i, (name, value)) in [
                        ("调低", level.saturating_sub(5).max(1)),
                        ("调高", (level + 5).min(100)),
                    ]
                    .iter()
                    .enumerate()
                    {
                        pill(
                            s,
                            PANEL,
                            &format!("light-{i}"),
                            [828. + i as f32 * 204., 546., 188., 70.],
                            name,
                            &format!("light:{value}"),
                            false,
                        );
                    }
                }
            }
            NETWORK => {
                link(s, 0, 2, "无线连接与已配对设备");
                link(s, 1, 4, "手机互联与远程安卓");
            }
            APPS => {
                link(s, 0, LIST, "已安装的桌面应用与自启");
                link(s, 1, DEFAULTS, "网页、媒体与文档");
                link(s, 2, 5, "授权与访问记录");
            }
            SYSTEM => {
                for (i, (dest, badge, sub)) in [
                    (ABOUT, "visor", "版本与硬件"),
                    (STORAGE, "drive", "容量与个人文件"),
                    (ACCOUNT, "apps", "账户与访客空间"),
                    (POWER, "layers", "节能与闲置时间"),
                    (REGIONAL, "phone", "语言、日期和时区"),
                    (UPDATES, "assistant", "签名与安装状态"),
                    (6, "assistant", "模型与助手偏好"),
                    (RESET, "windows", "布局、偏好与数据"),
                ]
                .into_iter()
                .enumerate()
                {
                    panel::item(
                        s,
                        &format!("row-{i}"),
                        [
                            LEFT + (i % 2) as f32 * (HALF + GAP),
                            TOP + (i / 2) as f32 * 134.,
                            HALF,
                            116.,
                        ],
                        &format!("go:{dest}"),
                        badge,
                        TITLES[dest],
                        sub,
                    );
                }
            }
            DISPLAY..=ZONE => return self.management_page(s, tab, page, state),
            ABOUT => {
                let base = pair(&info["distribution"], &info["distribution_version"]);
                let kernel = info["kernel"].as_str().map(|v| format!("Linux {v}"));
                panel::facts(
                    s,
                    TOP,
                    60.,
                    [
                        ("系统名称", fact(&info["name"])),
                        ("系统版本", fact(&info["version"])),
                        ("版本代号", fact(&info["codename"])),
                        ("基础发行版", if base.is_empty() { "未提供" } else { &base }),
                        ("内核版本", kernel.as_deref().unwrap_or("未提供")),
                    ]
                    .into_iter(),
                );
                let hardware = [
                    info["arch"].as_str().map(str::to_owned),
                    info["memory"]
                        .as_u64()
                        .map(|_| format!("{} 运行内存", capacity(&info["memory"]))),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join("  ·  ");
                for (i, (dest, badge, caption)) in [
                    (VERSIONS, "layers", "空间桌面与系统服务"),
                    (
                        HARDWARE,
                        "visor",
                        if hardware.is_empty() {
                            "架构、内存与显示"
                        } else {
                            &hardware
                        },
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    panel::item(
                        s,
                        &format!("about-{dest}"),
                        [LEFT, 432. + i as f32 * 112., WIDTH, 96.],
                        &format!("go:{dest}"),
                        badge,
                        TITLES[dest],
                        caption,
                    );
                }
            }
            HARDWARE => {
                let profile = &state["device_capability_profile"];
                let eyes = &profile["eye_viewports_px"];
                let viewport = |i: usize| match (eyes[i][0].as_u64(), eyes[i][1].as_u64()) {
                    (Some(w), Some(h)) if w > 0 && h > 0 => format!("{w} × {h}"),
                    _ => "未提供".into(),
                };
                let metric = |key: &str, unit: &str| {
                    profile[key]
                        .as_f64()
                        .filter(|v| *v > 0.)
                        .map_or("未提供".into(), |n| format!("{n:.1}{unit}"))
                };
                let specs = [
                    ("系统架构", fact(&info["arch"]).to_owned()),
                    ("系统可用总内存", capacity(&info["memory"])),
                    ("左眼视口", viewport(0)),
                    ("右眼视口", viewport(1)),
                    ("显示刷新率", metric("refresh_rate_hz", " Hz")),
                    ("水平视场角", metric("fov_horizontal_deg", "°")),
                ];
                panel::facts(s, TOP, 86., specs.iter().map(|(k, v)| (*k, v.as_str())));
            }
            VERSIONS => {
                let mut groups = ["desktop", "services"].into_iter().filter_map(|k| {
                    self.versions[k]
                        .as_array()
                        .filter(|a| !a.is_empty())
                        .map(|a| (k, a))
                });
                if let Some((key, items)) = groups.nth(page) {
                    label(
                        s,
                        "group",
                        [LEFT, TOP, WIDTH, 40.],
                        if key == "desktop" {
                            "空间桌面"
                        } else {
                            "系统服务"
                        },
                        "taskbar.heading",
                    );
                    panel::facts(
                        s,
                        152.,
                        78.,
                        items.iter().map(|v| (fact(&v[0]), fact(&v[1]))),
                    );
                    return groups.next().is_some();
                }
                note(s, 100., "未读取到已安装组件的版本信息");
            }
            LAYOUT => {
                label(
                    s,
                    "size-title",
                    [LEFT, TOP, WIDTH, 46.],
                    "新应用窗口的初始大小",
                    "taskbar.heading",
                );
                let cell = (WIDTH - 2. * GAP) / 3.;
                for (i, (value, text, scale)) in [
                    ("small", "小", 0.8),
                    ("standard", "标准", 1.),
                    ("large", "大", 1.2),
                ]
                .into_iter()
                .enumerate()
                {
                    let x = LEFT + i as f32 * (cell + GAP);
                    let active = self.preferences["size"] == value;
                    let id = format!("preview-{i}");
                    s.push(
                        Widget::button(
                            &id,
                            [x, 164., cell, 222.],
                            "",
                            &format!("size:{value}"),
                            if active { "tile.active" } else { SHEET },
                        )
                        .parent(PANEL),
                    );
                    let w = 160. * scale;
                    let h = 98. * scale;
                    let rect = [(cell - w) * 0.5, 84. - h * 0.5, w, h];
                    s.push(
                        Widget::icon(
                            &format!("size-{i}"),
                            rect,
                            if active {
                                "xr-settings-preview-active"
                            } else {
                                "xr-settings-preview-neutral"
                            },
                            "text.primary",
                        )
                        .parent(&id),
                    );
                    s.push(
                        Widget::text(
                            &format!("caption-{i}"),
                            [0., 162., cell, 44.],
                            text,
                            "label.center",
                        )
                        .parent(&id),
                    );
                }
                if let Some(mode) = state["taskbar"].as_str() {
                    label(
                        s,
                        "bar-title",
                        [LEFT, 420., WIDTH, 48.],
                        "任务栏位置",
                        "taskbar.heading",
                    );
                    for (i, (value, text)) in [("fixed", "固定在空间中"), ("follow", "跟随视线")]
                        .into_iter()
                        .enumerate()
                    {
                        s.push(
                            Widget::button(
                                &format!("mode-{i}"),
                                [LEFT + i as f32 * (HALF + GAP), 484., HALF, 80.],
                                text,
                                &format!("taskbar:{value}"),
                                if mode == value {
                                    "button.primary"
                                } else {
                                    SHEET
                                },
                            )
                            .parent(PANEL),
                        );
                    }
                }
            }
            STORAGE => {
                let fs = &info["storage"];
                note(
                    s,
                    TOP,
                    &format!(
                        "主目录所在分区   可用 {}  /  {}",
                        capacity(&fs["available"]),
                        capacity(&fs["total"])
                    ),
                );
                if self.scanning() {
                    label(
                        s,
                        "scanning",
                        [LEFT, 164., WIDTH, 70.],
                        "正在统计个人文件…",
                        "text.primary",
                    );
                } else {
                    pill(
                        s,
                        PANEL,
                        "scan",
                        [LEFT, 164., WIDTH, 70.],
                        if self.storage.is_null() {
                            "统计个人文件"
                        } else {
                            "重新统计个人文件"
                        },
                        "scan",
                        false,
                    );
                    if let Some(totals) = self.storage["totals"].as_object() {
                        if totals.is_empty() {
                            label(
                                s,
                                "empty-folders",
                                [LEFT, 264., WIDTH, 56.],
                                "没有已配置的个人文件夹",
                                "text.secondary",
                            );
                        }
                        if !totals.is_empty() {
                            let folders: Vec<_> = [
                                ("DOWNLOAD", "下载"),
                                ("MUSIC", "音乐"),
                                ("PICTURES", "图片"),
                                ("VIDEOS", "视频"),
                                ("DOCUMENTS", "文档"),
                            ]
                            .into_iter()
                            .filter_map(|(key, name)| totals.get(key).map(|v| (name, capacity(v))))
                            .collect();
                            panel::facts(
                                s,
                                264.,
                                70.,
                                folders.iter().map(|(k, v)| (*k, v.as_str())),
                            );
                        }
                    }
                }
            }
            LIST | CHOOSER => {
                let summary = if tab == LIST {
                    self.catalog["count"]
                        .as_u64()
                        .map_or("应用列表不可用".to_owned(), |n| {
                            format!("共 {n} 个应用")
                        })
                } else {
                    format!(
                        "{}   当前  {}",
                        TYPES[self.category].1,
                        short(self.catalog["default"].as_str().unwrap_or("未设置"), 20)
                    )
                };
                note(s, TOP, &summary);
                if self.catalog["count"] == 0 {
                    label(
                        s,
                        "empty-apps",
                        [LEFT, 170., WIDTH, 60.],
                        "没有可用的应用",
                        "text.secondary",
                    );
                }
                for (i, app) in self.catalog["items"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                {
                    let status = if app["selected"] == true {
                        "当前默认"
                    } else if tab == LIST && app["start"] == true {
                        "登录时启动"
                    } else {
                        ""
                    };
                    row(
                        s,
                        i,
                        156. + i as f32 * 98.,
                        fact(&app["name"]),
                        status,
                        &format!("app:{i}"),
                    );
                }
                return self.catalog["count"]
                    .as_u64()
                    .is_some_and(|n| n as usize > (page + 1) * 5);
            }
            DETAIL => {
                let app = &self.selected;
                label(
                    s,
                    "app-title",
                    [LEFT, TOP, WIDTH, 54.],
                    fact(&app["name"]),
                    "text.primary",
                );
                let mut rows = Vec::new();
                if let Some(origin) = app["origin"].as_str() {
                    rows.push((
                        "安装来源",
                        if origin == "user" {
                            "当前用户"
                        } else {
                            "系统软件包"
                        }
                        .to_owned(),
                    ));
                }
                if let Some(version) = app["version"].as_str() {
                    rows.push(("软件包版本", version.to_owned()));
                }
                if app["size"].is_number() {
                    rows.push(("软件包占用", capacity(&app["size"])));
                }
                let y = if rows.is_empty() {
                    170.
                } else {
                    panel::facts(s, 170., 84., rows.iter().map(|(k, v)| (*k, v.as_str())));
                    206. + 84. * rows.len() as f32
                };
                toggle(s, y, "登录空间桌面时启动", "startup", &app["start"]);
                panel::item(
                    s,
                    "app-policy",
                    [LEFT, y + 88., WIDTH, 92.],
                    "go:27",
                    "layers",
                    "权限与应用数据",
                    "通知、设备访问与存储管理",
                );
            }
            DEFAULTS => {
                for (i, (_, name)) in TYPES.iter().enumerate() {
                    let entry = self.handlers.get(i).unwrap_or(&Value::Null);
                    let count = entry["count"]
                        .as_u64()
                        .map_or_else(|| "暂不可用".to_owned(), |n| format!("{n} 个候选"));
                    panel::detail_row(
                        s,
                        i,
                        TOP + i as f32 * 108.,
                        name,
                        entry["default"].as_str().unwrap_or("未设置默认应用"),
                        &count,
                        &format!("mime:{i}"),
                    );
                }
            }
            SEARCH => {
                let text = if self.query.is_empty() {
                    "输入名称或拼音"
                } else {
                    &self.query
                };
                pill(
                    s,
                    PANEL,
                    "entry",
                    [LEFT, TOP, 680., 64.],
                    &short(text, 32),
                    "entry",
                    true,
                );
                pill(
                    s,
                    PANEL,
                    "clear-search",
                    [1040., TOP, 180., 64.],
                    "清空",
                    "clear-search",
                    false,
                );
                let q = self.query.trim().to_lowercase();
                let mut results = SEARCH_INDEX
                    .iter()
                    .filter(|(id, keys)| TITLES[*id].contains(&q) || keys.contains(&q))
                    .skip(page * 5)
                    .peekable();
                if results.peek().is_none() {
                    note(s, 182., "没有匹配的设置");
                }
                for (i, (dest, _)) in results.by_ref().take(5).enumerate() {
                    row(
                        s,
                        i,
                        180. + i as f32 * 96.,
                        TITLES[*dest],
                        "",
                        &format!("go:{dest}"),
                    );
                }
                return results.next().is_some();
            }
            _ => {}
        }
        false
    }
}
