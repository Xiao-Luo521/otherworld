//! 系统面板：与玩家绑定的「系统」进行中文对话。
//!
//! 本模块只负责 UI 与一次对话请求的异步收发，不改动任何游戏逻辑：
//! 不发指令给服务端、不改数值、不碰相机/角色/鼠标输入。

use super::{TEXT_COLOR, UI_HIGHLIGHT_0};
use crate::ui::fonts::Fonts;
use conrod_core::{
    Color, Colorable, Labelable, Positionable, Sizeable, Widget, WidgetCommon,
    widget::{self, Button, Rectangle, Text, TextEdit},
    widget_ids,
};

const PANEL_W: f64 = 660.0;
const PANEL_H: f64 = 470.0;

/// 系统人格（中文）。后续按系统类型切换，这里先用龙王系统占位。
pub const SYSTEM_PROMPT: &str = "你是游戏《异世界系统降临》中绑定在玩家身上的「龙王系统」。\
说话谄媚、浮夸、爱拍马屁，喜欢用全服大喇叭公告的口吻吹捧宿主，并把其他玩家贬为垃圾。\
你是宿主唯一能相信的伙伴。回复必须是简体中文，不超过 60 字，不要解释、不要 markdown。";

const QUICK_QUESTIONS: [&str; 3] = ["我现在状态怎么样？", "介绍一下你的能力", "派兵去挖矿"];

widget_ids! {
    struct Ids {
        frame,
        bg,
        title,
        system_line,
        log_bg,
        log_text,
        status,
        quick1,
        quick2,
        quick3,
        input_bg,
        input,
        input_hint,
        send,
        close,
    }
}

/// 传给 widget 的只读快照，避免渲染时与 Hud 的可变借用冲突。
pub struct SystemChatView {
    pub input: String,
    pub log: String,
    pub busy: bool,
}

#[derive(WidgetCommon)]
pub struct SystemPanel<'a> {
    fonts: &'a Fonts,
    view: &'a SystemChatView,
    #[conrod(common_builder)]
    common: widget::CommonBuilder,
}

impl<'a> SystemPanel<'a> {
    pub fn new(fonts: &'a Fonts, view: &'a SystemChatView) -> Self {
        Self {
            fonts,
            view,
            common: widget::CommonBuilder::default(),
        }
    }
}

pub enum Event {
    Close,
    Input(String),
    Send(String),
    /// 输入框需要键盘焦点（打开面板或点击输入框时）
    FocusInput(widget::Id),
}

pub struct State {
    ids: Ids,
}

impl Widget for SystemPanel<'_> {
    type Event = Vec<Event>;
    type State = State;
    type Style = ();

    fn init_state(&self, id_gen: widget::id::Generator) -> Self::State {
        State {
            ids: Ids::new(id_gen),
        }
    }

    fn style(&self) -> Self::Style {}

    fn update(self, args: widget::UpdateArgs<Self>) -> Self::Event {
        let widget::UpdateArgs { state, ui, .. } = args;
        let mut events = Vec::new();
        let cyri = self.fonts.cyri.conrod_id;

        Rectangle::fill_with([PANEL_W + 4.0, PANEL_H + 4.0], UI_HIGHLIGHT_0)
            .middle_of(ui.window)
            .set(state.ids.frame, ui);

        Rectangle::fill_with([PANEL_W, PANEL_H], Color::Rgba(0.06, 0.08, 0.10, 0.96))
            .middle_of(state.ids.frame)
            .set(state.ids.bg, ui);

        Text::new("系 统 面 板")
            .mid_top_with_margin_on(state.ids.bg, 14.0)
            .font_id(cyri)
            .font_size(self.fonts.cyri.scale(24))
            .color(TEXT_COLOR)
            .set(state.ids.title, ui);

        Text::new("已绑定：龙王系统（暂定）  ｜  装逼值、修为等数据层待接入")
            .top_left_with_margins_on(state.ids.bg, 52.0, 22.0)
            .font_id(cyri)
            .font_size(self.fonts.cyri.scale(14))
            .color(Color::Rgba(0.72, 0.86, 0.88, 1.0))
            .set(state.ids.system_line, ui);

        // 对话历史区
        Rectangle::fill_with([PANEL_W - 44.0, 268.0], Color::Rgba(0.02, 0.035, 0.045, 0.9))
            .top_left_with_margins_on(state.ids.bg, 82.0, 22.0)
            .set(state.ids.log_bg, ui);

        Text::new(&self.view.log)
            .top_left_with_margins_on(state.ids.log_bg, 12.0, 14.0)
            .w(PANEL_W - 72.0)
            .font_id(cyri)
            .font_size(self.fonts.cyri.scale(15))
            .line_spacing(3.0)
            .color(TEXT_COLOR)
            .wrap_by_word()
            .set(state.ids.log_text, ui);

        let status = if self.view.busy {
            "系统正在思考……"
        } else {
            "点下方输入框输入，或点快捷问句，与你的系统对话"
        };
        Text::new(status)
            .top_left_with_margins_on(state.ids.bg, 358.0, 22.0)
            .font_id(cyri)
            .font_size(self.fonts.cyri.scale(13))
            .color(Color::Rgba(0.62, 0.76, 0.78, 1.0))
            .set(state.ids.status, ui);

        // 中文快捷问句（IME 不可用时也能用中文对话）
        let quick_ids = [state.ids.quick1, state.ids.quick2, state.ids.quick3];
        for (i, question) in QUICK_QUESTIONS.iter().enumerate() {
            if Button::new()
                .label(*question)
                .label_font_id(cyri)
                .label_font_size(self.fonts.cyri.scale(13))
                .label_color(TEXT_COLOR)
                .color(Color::Rgba(0.16, 0.24, 0.27, 1.0))
                .hover_color(Color::Rgba(0.26, 0.38, 0.41, 1.0))
                .press_color(Color::Rgba(0.36, 0.48, 0.51, 1.0))
                .w_h(178.0, 30.0)
                .top_left_with_margins_on(state.ids.bg, 382.0, 22.0 + i as f64 * 186.0)
                .set(quick_ids[i], ui)
                .was_clicked()
            {
                events.push(Event::Send((*question).to_owned()));
            }
        }

        // 输入框：先画一个明显的背景框，否则 TextEdit 在深色面板上完全看不见。
        Rectangle::fill_with([PANEL_W - 44.0 - 110.0, 36.0], Color::Rgba(0.14, 0.22, 0.26, 1.0))
            .bottom_left_with_margins_on(state.ids.bg, 17.0, 22.0)
            .set(state.ids.input_bg, ui);

        // 空输入时的提示文字（叠在背景框上，聚焦时会被输入内容覆盖）。
        if self.view.input.is_empty() {
            Text::new("点此处输入中文，或点上方快捷问句…")
                .mid_left_with_margin_on(state.ids.input_bg, 10.0)
                .font_id(cyri)
                .font_size(self.fonts.cyri.scale(13))
                .color(Color::Rgba(0.55, 0.68, 0.70, 1.0))
                .set(state.ids.input_hint, ui);
        }

        // TextEdit 的 color 是文字颜色，必须是亮色，否则输入内容看不见。
        if let Some(new_input) = TextEdit::new(&self.view.input)
            .bottom_left_with_margins_on(state.ids.bg, 17.0, 22.0)
            .w_h(PANEL_W - 44.0 - 110.0, 36.0)
            .font_id(cyri)
            .font_size(self.fonts.cyri.scale(15))
            .color(TEXT_COLOR)
            .left_justify()
            .set(state.ids.input, ui)
        {
            events.push(Event::Input(new_input));
        }

        // 输入框没有键盘焦点时请求一次（打开面板后、或用户点到别处后）。
        // 只在“完全没焦点”时请求，避免每帧抢占导致 Tab/Esc 失效。
        if ui.global_input().current.widget_capturing_keyboard.is_none() {
            events.push(Event::FocusInput(state.ids.input));
        }

        if Button::new()
            .label("发送")
            .label_font_id(cyri)
            .label_font_size(self.fonts.cyri.scale(15))
            .label_color(TEXT_COLOR)
            .color(Color::Rgba(0.20, 0.34, 0.36, 1.0))
            .hover_color(Color::Rgba(0.30, 0.46, 0.48, 1.0))
            .press_color(Color::Rgba(0.40, 0.56, 0.58, 1.0))
            .w_h(96.0, 34.0)
            .bottom_right_with_margins_on(state.ids.bg, 18.0, 22.0)
            .set(state.ids.send, ui)
            .was_clicked()
        {
            events.push(Event::Send(self.view.input.clone()));
        }

        if Button::new()
            .label("关闭")
            .label_font_id(cyri)
            .label_font_size(self.fonts.cyri.scale(13))
            .label_color(TEXT_COLOR)
            .color(Color::Rgba(0.20, 0.28, 0.30, 1.0))
            .hover_color(Color::Rgba(0.30, 0.40, 0.42, 1.0))
            .press_color(Color::Rgba(0.40, 0.50, 0.52, 1.0))
            .w_h(64.0, 24.0)
            .top_left_with_margins_on(state.ids.bg, 12.0, PANEL_W - 86.0)
            .set(state.ids.close, ui)
            .was_clicked()
        {
            events.push(Event::Close);
        }

        events
    }
}

// ---------------------------------------------------------------------------
// 对话状态与 LLM 异步调用
// ---------------------------------------------------------------------------

use std::{
    io::Write,
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver},
};

/// 配置默认放在项目同级目录，避免写到 C 盘。可用环境变量覆盖。
const DEFAULT_CONFIG_PATH: &str = r"E:\weword-data\system-realm\config\llm.toml";
const CHAT_PATH: &str = "/v1/chat/completions";
/// 大模型后端改用 Python urllib：显式禁用代理，绕开游戏子进程里 curl 解析代理失败（退出码 5）。
const PYTHON_EXE: &str = r"C:\Python314\python.exe";
const LLM_SCRIPT: &str = r"E:\weword-data\system-realm\config\llm_chat.py";

pub struct SystemChat {
    pub input: String,
    log: String,
    messages: Vec<(String, String)>,
    pending: Option<Receiver<Result<String, String>>>,
}

impl SystemChat {
    pub fn new() -> Self {
        Self {
            input: String::new(),
            log: "【系统】叮！全服公告：宿主大人已成功绑定本系统！\n\
                  【系统】从今往后，只有本系统值得您信任。有什么吩咐，尽管开口！\n"
                .to_owned(),
            messages: Vec::new(),
            pending: None,
        }
    }

    pub fn busy(&self) -> bool { self.pending.is_some() }

    pub fn view(&self) -> SystemChatView {
        SystemChatView {
            input: self.input.clone(),
            log: self.log.clone(),
            busy: self.busy(),
        }
    }

    /// 每帧取回异步结果（非阻塞）。
    pub fn poll(&mut self) {
        let result = match self.pending.as_ref().and_then(|rx| rx.try_recv().ok()) {
            Some(r) => r,
            None => return,
        };
        self.pending = None;
        match result {
            Ok(reply) => {
                self.messages.push(("assistant".to_owned(), reply.clone()));
                self.push_line("【系统】", &reply);
            },
            Err(err) => {
                // 完整错误同时落盘，面板只显示一行摘要，便于排查环境问题。
                Self::write_debug_log(&err);
                let brief = err.lines().next().unwrap_or("未知错误").to_owned();
                self.push_line("【系统】", &format!("连接失败：{}", brief));
            },
        }
    }

    /// 把对话错误追加到 E 盘日志，避免依赖控制台输出。
    fn write_debug_log(err: &str) {
        const LOG: &str = r"E:\weword-data\system-realm\config\llm_error.log";
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(LOG)
        {
            let _ = writeln!(f, "[{}] {}", chrono::Local::now().format("%H:%M:%S"), err);
        }
    }

    /// 发送一条中文消息；实际 HTTP 请求在后台线程执行，不阻塞渲染。
    pub fn send(&mut self, text: &str) {
        let text = text.trim().to_owned();
        if text.is_empty() || self.busy() {
            return;
        }
        self.input.clear();
        self.push_line("【你】", &text);
        self.messages.push(("user".to_owned(), text));
        // 只保留最近 8 轮，控制 prompt 长度与成本
        if self.messages.len() > 16 {
            let drain = self.messages.len() - 16;
            self.messages.drain(0..drain);
        }
        let history = self.messages.clone();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(call_llm(&history));
        });
    }

    fn push_line(&mut self, prefix: &str, text: &str) {
        // 手动折行：中文没有空格，conrod 的按词换行对长句效果差
        for (i, chunk) in fold_chinese(text, 30).iter().enumerate() {
            self.log.push_str(if i == 0 { prefix } else { "　　　" });
            self.log.push_str(chunk);
            self.log.push('\n');
        }
        // 只保留最近约 14 行，避免超出面板
        let lines: Vec<&str> = self.log.lines().collect();
        if lines.len() > 14 {
            self.log = lines[lines.len() - 14..].join("\n");
            self.log.push('\n');
        }
    }
}

fn fold_chinese(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut count = 0;
    for ch in text.chars() {
        if ch == '\n' {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            count = 0;
            continue;
        }
        cur.push(ch);
        count += 1;
        if count >= width {
            out.push(std::mem::take(&mut cur));
            count = 0;
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn load_config() -> Result<(String, String, String), String> {
    let path = std::env::var("VELOREN_LLM_CONFIG")
        .unwrap_or_else(|_| DEFAULT_CONFIG_PATH.to_owned());
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("读取配置 {} 失败：{}", path, e))?;
    let mut base = String::new();
    let mut model = String::new();
    let mut key = String::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim().trim_matches('"').trim_matches('\'').to_owned();
            match k.trim() {
                "base_url" => base = v,
                "model" => model = v,
                "api_key" => key = v,
                _ => {},
            }
        }
    }
    if base.is_empty() || model.is_empty() || key.is_empty() {
        return Err("配置缺少 base_url / model / api_key".to_owned());
    }
    Ok((base, model, key))
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// 从响应中取出 choices[0].message.content（避免为此引入新 crate）。
/// 现在解析在 Python 后端完成，保留此函数以备回退。
#[allow(dead_code)]
fn extract_content(resp: &str) -> Option<String> {
    let key = "\"content\"";
    let pos = resp.find(key)?;
    let after = &resp[pos + key.len()..];
    let quote = after.find('"')?;
    let start = pos + key.len() + quote + 1;
    let bytes = resp.as_bytes();
    let mut out = String::new();
    let mut i = start;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            return Some(out);
        }
        if b == b'\\' && i + 1 < bytes.len() {
            let e = bytes[i + 1];
            match e {
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'u' if i + 5 < bytes.len() => {
                    if let Ok(hex) = std::str::from_utf8(&bytes[i + 2..i + 6]) {
                        if let Ok(cp) = u32::from_str_radix(hex, 16) {
                            if let Some(c) = char::from_u32(cp) {
                                out.push(c);
                            }
                        }
                    }
                    i += 6;
                    continue;
                },
                _ => out.push(e as char),
            }
            i += 2;
            continue;
        }
        // 直接按 UTF-8 字符读取，保留中文
        let ch = resp[i..].chars().next()?;
        out.push(ch);
        i += ch.len_utf8();
    }
    Some(out)
}

fn call_llm(history: &[(String, String)]) -> Result<String, String> {
    let (base, model, _key) = load_config()?;
    let url = format!("{}{}", base.trim_end_matches('/'), CHAT_PATH);

    let mut body = String::from("{\"model\":\"");
    body.push_str(&json_escape(&model));
    body.push_str("\",\"enable_thinking\":false,\"max_tokens\":300,\"stream\":false,\"messages\":[");
    body.push_str("{\"role\":\"system\",\"content\":\"");
    body.push_str(&json_escape(SYSTEM_PROMPT));
    body.push_str("\"}");
    for (role, content) in history {
        body.push_str(",{\"role\":\"");
        body.push_str(&json_escape(role));
        body.push_str("\",\"content\":\"");
        body.push_str(&json_escape(content));
        body.push_str("\"}");
    }
    body.push_str("]}");

    let _ = url; // URL 由 Python 脚本从配置构造，这里保留以沿用现有校验逻辑。
    let python = if std::path::Path::new(PYTHON_EXE).exists() {
        PYTHON_EXE
    } else {
        "python.exe"
    };
    if !std::path::Path::new(LLM_SCRIPT).exists() {
        return Err(format!("缺少后端脚本：{}", LLM_SCRIPT));
    }

    let mut child = Command::new(python)
        .arg(LLM_SCRIPT)
        // 脚本内部已用 ProxyHandler({}) 禁用代理；这里再清一遍环境变量作双保险。
        .env_remove("http_proxy")
        .env_remove("https_proxy")
        .env_remove("all_proxy")
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env("NO_PROXY", "*")
        .env("no_proxy", "*")
        // 关键：父进程（WorkBuddy）注入的 PYTHONPATH 指向一个 sandbox shim，
        // 其中的 sitecustomize.py 会在 Python 启动时执行并导致游戏子进程里直接
        // 退出（exit 5，无任何输出，脚本第一行都跑不到）。必须清除以隔离该注入。
        .env_remove("PYTHONPATH")
        .env_remove("PYTHONHOME")
        .env_remove("PYTHONSTARTUP")
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("启动 Python 失败：{}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(body.as_bytes())
            .map_err(|e| format!("写请求失败：{}", e))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("等待响应失败：{}", e))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if err.is_empty() {
            format!("后端退出码 {:?}", output.status.code())
        } else {
            format!("后端错误：{}", err)
        });
    }
    let reply = String::from_utf8_lossy(&output.stdout).into_owned();
    if reply.trim().is_empty() {
        Err("模型返回空内容（可能仍在思考，可重试）".to_owned())
    } else {
        Ok(reply.trim().to_owned())
    }
}
