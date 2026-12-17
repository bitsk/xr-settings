// SPDX-License-Identifier: GPL-3.0-or-later
use super::{LEFT, PANEL, SHEET, WIDTH, label, request};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::Path;
use xr_spatial_kit::{Scene, Widget, controls};

pub const TAB: usize = 6;

#[derive(Default)]
pub struct Zhiwei {
    state: Value,
    provider: usize,
    model: usize,
    // Never put the draft in a widget, panel route or debug snapshot.
    key: String,
    editing_key: bool,
    session_only: bool,
    shift: bool,
    caps: bool,
    control: bool,
    confirm: Option<Value>,
}

impl Zhiwei {
    pub fn modal(&self) -> bool {
        self.confirm.is_some()
    }

    pub fn cancel(&mut self) {
        self.confirm = None;
    }

    pub fn busy(&self) -> bool {
        self.state["probe"]["status"] == "checking"
            || matches!(
                self.state["runtime"]["status"].as_str(),
                Some("checking" | "installing")
            )
    }

    fn item(&self) -> &Value {
        &self.state["providers"][self.provider]
    }

    pub fn load(&mut self, broker: &Path) -> Result<()> {
        let status = request(broker, "zhiwei", json!({"op":"status"}))?;
        let providers = status["providers"].as_array().context("provider catalog")?;
        ensure!(
            providers.len() <= 3
                && providers
                    .iter()
                    .all(|p| p["models"].as_array().is_some_and(|m| !m.is_empty())),
            "invalid catalog"
        );
        let provider = providers
            .iter()
            .position(|p| p["id"] == status["provider"])
            .context("active provider")?;
        let model = providers[provider]["models"]
            .as_array()
            .context("model catalog")?
            .iter()
            .position(|m| *m == status["model"])
            .context("active model")?;
        *self = Self {
            session_only: status["scope"] == "session",
            state: status,
            provider,
            model,
            ..Self::default()
        };
        Ok(())
    }

    fn refresh(&mut self, state: Value) {
        // Discovery and key changes can reorder or remove catalog entries.
        let selected = &self.item()["models"][self.model];
        self.model = state["providers"][self.provider]["models"]
            .as_array()
            .and_then(|models| models.iter().position(|id| id == selected))
            .unwrap_or(0);
        self.state = state;
    }

    pub fn poll(&mut self, broker: &Path) -> Result<bool> {
        let status = request(broker, "zhiwei", json!({"op":"status"}))?;
        let changed =
            self.state["runtime"] != status["runtime"] || self.state["probe"] != status["probe"];
        self.refresh(status);
        Ok(changed)
    }

    pub fn keyboard(&mut self, event: &Value) -> bool {
        if !self.editing_key || self.modal() || self.state.is_null() {
            return false;
        }
        if event["kind"] == "text" {
            if let Some(text) = event["text"].as_str()
                && text.bytes().all(|b| b.is_ascii_graphic())
                && self.key.len() + text.len() <= 4096
            {
                self.key.push_str(text);
                return true;
            }
            return false;
        }
        let Some(code) = event["keycode"].as_u64() else {
            return false;
        };
        let down = event["pressed"] == true;
        match code {
            42 | 54 => self.shift = down,
            29 | 56 => self.control = down,
            58 if down => self.caps = !self.caps,
            _ if !down || self.control => return false,
            14 => return self.key.pop().is_some(),
            _ if self.key.len() < 4096 => {
                for (first, plain, shifted) in [
                    (2, "1234567890-=", "!@#$%^&*()_+"),
                    (16, "qwertyuiop[]", "QWERTYUIOP{}"),
                    (30, "asdfghjkl;'`", "ASDFGHJKL:\"~"),
                    (43, "\\zxcvbnm,./", "|ZXCVBNM<>?"),
                ] {
                    if (first..first + plain.len() as u64).contains(&code) {
                        let i = (code - first) as usize;
                        let upper =
                            self.shift ^ (self.caps && plain.as_bytes()[i].is_ascii_alphabetic());
                        self.key
                            .push(if upper { shifted } else { plain }.as_bytes()[i] as char);
                        return true;
                    }
                }
            }
            _ => {}
        }
        false
    }

    pub fn action(&mut self, broker: &Path, action: &str) -> Result<&'static str> {
        self.editing_key = action == "entry";
        if !self.editing_key {
            self.shift = false;
            self.control = false;
        }
        let mut message = "";
        let value = match action {
            "entry" => return Ok("输入新密钥后点保存，留空保留原密钥"),
            "z-reset" => {
                self.load(broker)?;
                return Ok("已重新读取设置");
            }
            "z-cancel" => {
                self.cancel();
                return Ok("");
            }
            "z-approve" => self.confirm.take().context("confirmation expired")?,
            "z-clear" => {
                self.confirm = Some(json!({"op":"clear","provider":self.item()["id"]}));
                return Ok("");
            }
            "z-scope" => {
                self.session_only = !self.session_only;
                return Ok("生效范围仅限模型，密钥按供应商保存");
            }
            "z-probe" => json!({"op":"probe","provider":self.item()["id"]}),
            "z-check" => json!({"op":"check"}),
            "z-install" => {
                self.confirm =
                    Some(json!({"op":"install","version":self.state["runtime"]["candidate"]}));
                return Ok("");
            }
            "z-save" => {
                let mut v = json!({"op":"save","provider":self.item()["id"],"model":self.item()["models"][self.model]});
                v["scope"] = json!(if self.session_only {
                    "session"
                } else {
                    "default"
                });
                if !self.key.is_empty() {
                    v["api_key"] = std::mem::take(&mut self.key).into();
                }
                v
            }
            "z-model" => {
                let count = self.item()["models"].as_array().context("models")?.len();
                self.model = (self.model + 1) % count;
                return Ok("点保存后生效");
            }
            _ => {
                let index = action
                    .strip_prefix("z-provider-")
                    .context("provider")?
                    .parse::<usize>()?;
                ensure!(
                    self.state["providers"][index]["id"].is_string(),
                    "provider missing"
                );
                if self.provider != index {
                    self.key.clear();
                    self.provider = index;
                    self.model = 0;
                }
                return Ok("点保存后生效");
            }
        };
        if value["op"] == "clear" {
            self.key.clear();
            message = "已删除该供应商的密钥";
        }
        if value["op"] == "save" {
            message = "已保存，下一次请求生效";
        }
        self.refresh(request(broker, "zhiwei", value)?);
        Ok(message)
    }

    pub fn render(&self, scene: &mut Scene) {
        let item = self.item();
        let runtime = &self.state["runtime"];
        if let Some(confirm) = &self.confirm {
            let (title, body, yes) = if confirm["op"] == "clear" {
                (
                    "删除 API Key",
                    format!(
                        "删除 {} 密钥后需重新输入才能使用。",
                        item["name"].as_str().unwrap_or("")
                    ),
                    "删除密钥",
                )
            } else {
                (
                    "更新 DSH 内核",
                    format!(
                        "安装软件源版本 {}，可能需要系统授权。",
                        confirm["version"].as_str().unwrap_or("")
                    ),
                    "安装更新",
                )
            };
            controls::confirmation(
                scene,
                PANEL,
                [224., 176., 800., 354.],
                title,
                &body,
                ("z-cancel", "取消"),
                ("z-approve", yes),
            );
            return;
        }
        let mut button = |id: &str, rect, text: &str, on: bool, enabled: bool| {
            scene.push(
                Widget::button(
                    id,
                    rect,
                    text,
                    id,
                    if on { "button.primary" } else { SHEET },
                )
                .enabled(enabled)
                .parent(PANEL),
            );
        };
        let Some(providers) = self.state["providers"].as_array() else {
            button(
                "z-reset",
                [LEFT, 130., WIDTH, 80.],
                "知微设置不可用 · 重试",
                false,
                true,
            );
            return;
        };
        for (i, p) in providers.iter().enumerate() {
            button(
                &format!("z-provider-{i}"),
                [LEFT + i as f32 * 298., 100., 280., 72.],
                p["name"].as_str().unwrap_or(""),
                self.provider == i,
                true,
            );
        }
        button(
            "z-model",
            [LEFT, 188., WIDTH, 72.],
            &format!(
                "模型   {}    ›",
                item["models"][self.model].as_str().unwrap_or("")
            ),
            false,
            true,
        );
        let configured = item["configured"] == true;
        let key_text = if self.key.is_empty() {
            if configured {
                "API Key 已保存 · 点按更换".into()
            } else {
                "输入 API Key".into()
            }
        } else {
            format!("••••••   已输入 {} 位", self.key.len())
        };
        button("entry", [LEFT, 276., 578., 72.], &key_text, false, true);
        button(
            "z-clear",
            [940., 276., 280., 72.],
            "删除密钥",
            false,
            configured,
        );
        button("z-reset", [888., 18., 252., 60.], "重新读取", false, true);
        button(
            "z-scope",
            [LEFT, 364., 280., 72.],
            if self.session_only {
                "本次会话"
            } else {
                "设为默认"
            },
            self.session_only,
            true,
        );
        let probe = &self.state["probe"];
        let probe_text = if probe["provider"] != item["id"] {
            "验证并获取模型"
        } else {
            match probe["status"].as_str() {
                Some("checking") => "正在验证…",
                Some("connected") => "已获取模型",
                Some("failed") => "验证失败 · 重试",
                _ => "验证并获取模型",
            }
        };
        button(
            "z-probe",
            [642., 364., 280., 72.],
            probe_text,
            false,
            configured && self.key.is_empty() && !self.busy(),
        );
        button("z-save", [940., 364., 280., 72.], "保存配置", true, true);
        button(
            "z-check",
            [LEFT, 564., 430., 72.],
            "检查更新",
            false,
            !self.busy(),
        );
        button(
            "z-install",
            [790., 564., 430., 72.],
            "安装更新",
            false,
            runtime["status"] == "available",
        );
        let status = match runtime["status"].as_str() {
            Some("idle") => "尚未检查",
            Some("missing") => "未安装受管运行包",
            Some("busy") => "请在当前任务完成后重试",
            Some("checking") => "正在刷新软件源",
            Some("installing") => "正在安装，请留意系统授权",
            Some("no_update") => "软件源未提供新版本",
            Some("available") => "可更新至",
            Some("updated") => "已更新并验证配置",
            Some("changed") => "版本已变化，请重新检查",
            Some("unsupported") => "请先升级配套的知微组件",
            Some("service_error") => "请检查软件包服务与授权",
            _ => "失败，请检查软件源与授权",
        };
        label(
            scene,
            "z-runtime",
            [LEFT, 460., WIDTH, 44.],
            &format!(
                "DSH 内核    {}",
                runtime["current"].as_str().unwrap_or("未安装")
            ),
            "text.primary",
        );
        let candidate = if runtime["status"] == "available" {
            runtime["candidate"].as_str().unwrap_or("")
        } else {
            ""
        };
        label(
            scene,
            "z-progress",
            [LEFT, 506., WIDTH, 44.],
            &format!("{status} {candidate}"),
            "text.secondary",
        );
    }
}
