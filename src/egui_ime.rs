//! 输入法（IME）：组字、提交、候选框位置
//!
//! 链路全是 egui-winit 现成的：TextEdit 有焦点时往平台输出里填 `ime`，
//! `handle_platform_output` 据此调 `set_ime_allowed` / `set_ime_cursor_area`；
//! winit 的 `WindowEvent::Ime` 经 `on_window_event` 变成 `egui::Event::Ime`，
//! TextEdit 把组字串当成选中的一段临时文字插进正文，提交时换成定稿。
//!
//! egui 0.29 时 qi-gui 在这条链上补过两处，升到 egui / egui-winit 0.38 后上游都已自带，补丁已撤：
//! - 候选框位置：上游现在直接拿 `cursor_rect`（光标那一小块）交给系统，不再用整个输入框
//! - 组字清空：macOS 删光组字串时 winit 发 `Preedit("", None)`，上游现在原样转成
//!   `ImeEvent::Preedit { text: "" }`，TextEdit 会删掉临时文字
//!
//! 留下的只有诊断：`QI_GUI_IME_LOG=1` 时把收到的 winit 输入法事件、`set_ime_allowed` 的翻转和
//! 交给系统的光标区域（物理像素）打到标准错误。

use winit::event::Ime;

pub(crate) struct ImeTracker {
    log: bool,
    last_allowed: bool,
    last_area: Option<egui::Rect>,
}

impl ImeTracker {
    pub(crate) fn new() -> Self {
        ImeTracker {
            log: std::env::var("QI_GUI_IME_LOG").is_ok_and(|v| v == "1"),
            last_allowed: false,
            last_area: None,
        }
    }

    /// winit 的输入法事件交给 egui-winit **之前**调用
    pub(crate) fn before_winit_event(&mut self, ime: &Ime) {
        if self.log {
            eprintln!("qi-gui ime: winit {ime:?}");
        }
    }

    /// 平台输出交给 egui-winit **之前**调用
    pub(crate) fn before_platform_output(&mut self, out: &egui::PlatformOutput, ppp: f32) {
        if !self.log {
            return;
        }
        let allowed = out.ime.is_some();
        if allowed != self.last_allowed {
            self.last_allowed = allowed;
            eprintln!("qi-gui ime: set_ime_allowed({allowed})");
        }
        match out.ime.as_ref() {
            Some(ime) => {
                let px = ime.cursor_rect * ppp;
                if self.last_area != Some(px) {
                    self.last_area = Some(px);
                    eprintln!(
                        "qi-gui ime: set_ime_cursor_area x={:.0} y={:.0} w={:.0} h={:.0}（物理像素，光标所在）",
                        px.min.x,
                        px.min.y,
                        px.width(),
                        px.height()
                    );
                }
            }
            None => self.last_area = None,
        }
    }
}
