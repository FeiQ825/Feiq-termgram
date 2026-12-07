//! Read-only text viewer for small text attachments.
use super::{App, ChatId, TelegramCommand};
use std::path::Path;
use yazi_term::event::{KeyCode, KeyEvent, Modifiers};

#[derive(Clone, Debug)]
pub struct State {
    pub title: String,
    pub lines: Vec<String>,
    pub scroll: usize,
}

const MAX_VIEW_BYTES: u64 = 2 * 1024 * 1024;

impl App {
    pub(super) fn open_text_attachment(
        &mut self,
        chat_id: ChatId,
        message_id: i32,
    ) -> Vec<TelegramCommand> {
        let key = (chat_id, message_id);
        let path = self.downloaded_attachments.get(&key).cloned().or_else(|| {
            self.media_previews
                .get(&key)
                .and_then(|preview| preview.path.clone())
        });
        if let Some(path) = path.filter(|path| path.is_file()) {
            self.open_text_file(&path);
            return Vec::new();
        }
        let Some(attachment) = self
            .messages
            .get(&chat_id)
            .and_then(|messages| messages.iter().find(|message| message.id == message_id))
            .and_then(|message| message.attachment.as_ref())
        else {
            self.status_message = Some("附件已不可用".to_owned());
            return Vec::new();
        };
        if self.view_after_download.len() >= 128
            && let Some(oldest) = self.view_after_download.iter().next().copied()
        {
            self.view_after_download.remove(&oldest);
        }
        self.view_after_download.insert(key);
        self.queue_download(chat_id, message_id, attachment.source_id)
    }

    pub(super) fn open_text_file(&mut self, path: &Path) {
        let metadata = match std::fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) => {
                self.status_message = Some(format!("无法读取文件：{error}"));
                return;
            }
        };
        if metadata.len() > MAX_VIEW_BYTES {
            self.status_message = Some("文件超过 2 MB，按 O 用系统程序打开".to_owned());
            return;
        }
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.status_message = Some(format!("无法读取文件：{error}"));
                return;
            }
        };
        let text = String::from_utf8_lossy(&bytes);
        let lines = text.lines().map(ToOwned::to_owned).collect::<Vec<_>>();
        self.text_view = Some(State {
            title: path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("文本")
                .to_owned(),
            lines,
            scroll: 0,
        });
        self.status_message = None;
    }

    pub(super) fn handle_text_view_key(&mut self, key: &KeyEvent) -> Vec<TelegramCommand> {
        if key.modifiers.contains(Modifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return self.quit();
        }
        let Some(view) = &mut self.text_view else {
            return Vec::new();
        };
        let page = 20;
        match key.code {
            KeyCode::Escape | KeyCode::Char('q') => self.text_view = None,
            KeyCode::Down | KeyCode::Char('j') => view.scroll = view.scroll.saturating_add(1),
            KeyCode::Up | KeyCode::Char('k') => view.scroll = view.scroll.saturating_sub(1),
            KeyCode::PageDown | KeyCode::Char(' ') => {
                view.scroll = view.scroll.saturating_add(page);
            }
            KeyCode::PageUp => view.scroll = view.scroll.saturating_sub(page),
            KeyCode::Home | KeyCode::Char('g') => view.scroll = 0,
            KeyCode::End | KeyCode::Char('G') => {
                view.scroll = view.lines.len().saturating_sub(1);
            }
            _ => {}
        }
        if let Some(view) = &mut self.text_view {
            view.scroll = view.scroll.min(view.lines.len().saturating_sub(1));
        }
        Vec::new()
    }

    pub(super) fn handle_text_view_mouse(
        &mut self,
        mouse: yazi_term::event::MouseEvent,
    ) -> Vec<TelegramCommand> {
        use yazi_term::event::{MouseButton, MouseEventKind};
        let Some(view) = &mut self.text_view else {
            return Vec::new();
        };
        match mouse.kind {
            MouseEventKind::ScrollUp => view.scroll = view.scroll.saturating_sub(3),
            MouseEventKind::ScrollDown => view.scroll = view.scroll.saturating_add(3),
            MouseEventKind::Down(MouseButton::Right) => self.text_view = None,
            _ => {}
        }
        if let Some(view) = &mut self.text_view {
            view.scroll = view.scroll.min(view.lines.len().saturating_sub(1));
        }
        Vec::new()
    }
}
