use super::{App, Path, PathBuf, TelegramCommand, open_path, reveal_path, sanitize_terminal_line};
use crate::model::ChatId;

impl App {
    pub(super) fn preview_selected_media(&mut self) -> Vec<TelegramCommand> {
        let message = self.selected_message.and_then(|id| {
            self.active_messages()
                .iter()
                .find(|message| message.id == id)
                .cloned()
        });
        let Some(message) =
            message.filter(|message| message.id > 0 && message.attachment.is_some())
        else {
            self.status_message = Some("请选择图片、视频或文件".to_owned());
            return Vec::new();
        };
        let Some(attachment) = message.attachment.clone() else {
            return Vec::new();
        };
        if attachment.supports_preview() {
            return self.activate_attachment(message.chat_id, message.id, &message);
        }
        if attachment.is_text() {
            return self.open_text_attachment(message.chat_id, message.id);
        }
        if attachment.opens_externally() {
            return self.open_selected_attachment(message.chat_id, message.id);
        }
        self.status_message = Some("这个附件类型暂不支持直接打开 · 按 O 在访达中显示".to_owned());
        Vec::new()
    }

    pub(super) fn open_selected_attachment(
        &mut self,
        chat_id: ChatId,
        message_id: i32,
    ) -> Vec<TelegramCommand> {
        let Some(message) = self
            .messages
            .get(&chat_id)
            .and_then(|messages| messages.iter().find(|message| message.id == message_id))
            .cloned()
        else {
            self.status_message = Some("附件已不可用".to_owned());
            return Vec::new();
        };
        let Some(attachment) = message.attachment.as_ref() else {
            self.status_message = Some("这条消息没有附件".to_owned());
            return Vec::new();
        };
        let key = (chat_id, message_id);
        let path = self.downloaded_attachments.get(&key).cloned().or_else(|| {
            // A video's media preview is only its poster frame; opening
            // that instead of the video would be wrong.
            (!attachment.preview_uses_thumbnail())
                .then(|| {
                    self.media_previews
                        .get(&key)
                        .and_then(|preview| preview.path.clone())
                })
                .flatten()
        });
        if let Some(path) = path.filter(|path| path.is_file()) {
            self.open_download(&path);
            return Vec::new();
        }
        if self.open_after_download.len() >= 128
            && let Some(oldest) = self.open_after_download.iter().next().copied()
        {
            self.open_after_download.remove(&oldest);
        }
        self.open_after_download.insert(key);
        self.queue_download(chat_id, message_id, attachment.source_id)
    }

    pub(super) fn open_download(&mut self, path: &Path) {
        self.status_message = Some(match open_path(path) {
            Ok(()) => format!(
                "已用系统默认程序打开 {}",
                sanitize_terminal_line(&path.display().to_string())
            ),
            Err(error) => format!(
                "无法打开附件：{}",
                sanitize_terminal_line(&error.to_string())
            ),
        });
    }

    pub(super) fn queue_download(
        &mut self,
        chat_id: ChatId,
        message_id: i32,
        media_id: Option<i64>,
    ) -> Vec<TelegramCommand> {
        if self
            .downloading_attachments
            .contains_key(&(chat_id, message_id))
        {
            self.status_message = Some("附件正在下载…".to_owned());
            return Vec::new();
        }
        let request_id = self.next_download_request_id;
        self.next_download_request_id = request_id.wrapping_add(1).max(1);
        self.downloading_attachments
            .insert((chat_id, message_id), request_id);
        self.status_message = Some("正在下载附件…".to_owned());
        vec![TelegramCommand::DownloadAttachment {
            chat_id,
            message_id,
            request_id,
            media_id,
        }]
    }

    pub(super) fn reveal_selected_attachment(&mut self) -> Vec<TelegramCommand> {
        let message = self
            .active_messages()
            .iter()
            .find(|message| Some(message.id) == self.selected_message)
            .cloned();
        let Some(message) =
            message.filter(|message| message.id > 0 && message.attachment.is_some())
        else {
            self.status_message = Some("请先选择一个可下载或已下载的附件".to_owned());
            return Vec::new();
        };
        let key = (message.chat_id, message.id);
        let path: Option<PathBuf> = self.downloaded_attachments.get(&key).cloned().or_else(|| {
            message
                .attachment
                .as_ref()
                .filter(|attachment| !attachment.preview_uses_thumbnail())
                .and_then(|_| self.media_previews.get(&key))
                .and_then(|preview| preview.path.clone())
        });
        if let Some(path) = path.filter(|path| path.is_file()) {
            self.reveal_download(&path);
            return Vec::new();
        }
        self.downloaded_attachments.remove(&key);
        if self.reveal_after_download.len() >= 128
            && let Some(oldest) = self.reveal_after_download.iter().next().copied()
        {
            self.reveal_after_download.remove(&oldest);
        }
        self.reveal_after_download.insert(key);
        self.queue_download(
            message.chat_id,
            message.id,
            message
                .attachment
                .and_then(|attachment| attachment.source_id),
        )
    }

    pub(super) fn reveal_download(&mut self, path: &Path) {
        self.status_message = Some(match reveal_path(path) {
            Ok(()) => format!(
                "已显示 {}",
                sanitize_terminal_line(&path.display().to_string())
            ),
            Err(error) => format!(
                "无法显示附件：{}",
                sanitize_terminal_line(&error.to_string())
            ),
        });
    }
}
