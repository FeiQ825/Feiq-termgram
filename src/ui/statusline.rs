//! Small, ordered status segments inspired by Yazi's status.lua and Codex's
//! finite status-line items. Ratatui owns cell layout; no upstream code is copied.

use super::{
    accent, clamp_u16, danger, muted, selected_text, success, text, truncate_cells, warning,
};
use crate::{
    app::{AppState, AttachmentState, Focus, MessageAction, Mode, StatusAction},
    event::ConnectionStatus,
    keymap::Context,
    model::Delivery,
    statusline::Item,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};
use unicode_width::UnicodeWidthStr;

struct Segment {
    text: String,
    style: Style,
    priority: u8,
    right: bool,
    action: Option<StatusAction>,
}

fn compact_item(item: Item) -> bool {
    matches!(
        item,
        Item::Mode
            | Item::Account
            | Item::Message
            | Item::Notifications
            | Item::Unread
            | Item::Connection
    )
}

pub(super) fn render(frame: &mut Frame<'_>, area: Rect, app: &mut AppState) {
    if area.is_empty() || !app.statusline_visible() {
        app.set_status_hit_regions(Vec::new());
        return;
    }
    let compact = app.statusline_compact();
    let mut segments = app
        .keymap
        .statusline
        .left
        .iter()
        .map(|item| (*item, false))
        .chain(app.keymap.statusline.right.iter().map(|item| (*item, true)))
        .filter(|(item, _)| !compact || compact_item(*item))
        .filter_map(|(item, right)| {
            segment(
                item,
                right,
                app,
                area.width < crate::sidebar::MIN_SPLIT_WIDTH,
            )
        })
        .collect::<Vec<_>>();
    let width = usize::from(area.width);
    while total_width(&segments) > width {
        let Some((index, entry)) = segments
            .iter()
            .enumerate()
            .min_by_key(|(_, entry)| entry.priority)
        else {
            break;
        };
        if entry.priority >= 90 {
            let excess = total_width(&segments).saturating_sub(width);
            let remaining = entry.text.width().saturating_sub(excess);
            if remaining == 0 {
                segments.remove(index);
            } else {
                segments[index].text = truncate_cells(&entry.text, remaining);
            }
            continue;
        }
        segments.remove(index);
    }
    let right_width = segments
        .iter()
        .filter(|segment| segment.right)
        .map(|segment| segment.text.width() + 1)
        .sum::<usize>();
    let columns = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(clamp_u16(right_width.min(width))),
    ])
    .split(area);
    let mut hit_regions = Vec::new();
    for (right, column) in [(false, columns[0]), (true, columns[1])] {
        let mut remaining = usize::from(column.width);
        let mut spans = Vec::new();
        let mut x = column.x;
        for segment in segments.iter().filter(|segment| segment.right == right) {
            if remaining == 0 {
                break;
            }
            let text = truncate_cells(&segment.text, remaining.saturating_sub(1));
            let width = clamp_u16(text.width());
            if let Some(action) = segment.action {
                hit_regions.push((x, x.saturating_add(width), column.y, action));
            }
            x = x.saturating_add(width).saturating_add(1);
            remaining = remaining.saturating_sub(text.width() + 1);
            spans.push(Span::styled(text, segment.style));
            spans.push(Span::raw(" "));
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), column);
    }
    app.set_status_hit_regions(hit_regions);
}

fn total_width(segments: &[Segment]) -> usize {
    segments
        .iter()
        .map(|segment| segment.text.width() + 1)
        .sum()
}

fn segment(item: Item, right: bool, app: &AppState, narrow: bool) -> Option<Segment> {
    let (text, color, priority, action) = match item {
        Item::Mode => (
            match app.mode {
                Mode::Compose => " 输入 ",
                Mode::Edit => " 编辑 ",
                Mode::ForwardPrompt => " 转发 ",
                Mode::Poll => " 投票 ",
                Mode::Reactions => " 回应 ",
                Mode::Stickers => " 贴纸 ",
                Mode::DeletePrompt => " 删除 ",
                Mode::Command => " 命令 ",
                Mode::Filter | Mode::Search => " 搜索 ",
                Mode::Navigate if app.focus == Focus::Chats => " 聊天 ",
                Mode::Navigate if app.selected_message.is_some() => " 选择 ",
                Mode::Navigate => " 浏览 ",
                _ => " 查看 ",
            }
            .to_owned(),
            accent(),
            100,
            Some(StatusAction::ToggleMode),
        ),
        Item::App => ("Termgram".to_owned(), accent(), 10, None),
        Item::Account => (
            format!(
                "{} · {}",
                app.active_account(),
                app.user_name.as_deref().unwrap_or("Telegram")
            ),
            text(),
            60,
            Some(StatusAction::Accounts),
        ),
        Item::Connection => {
            let (text, color, priority) = connection(app);
            (text, color, priority, Some(StatusAction::Status))
        }
        Item::Unread => (unread(app), warning(), 45, Some(StatusAction::Unread)),
        Item::Activity => (app.focused_activity_label()?, accent(), 85, None),
        Item::Latency => (
            app.metrics
                .latency
                .filter(|sample| !sample.expired() && app.connection == ConnectionStatus::Online)
                .map_or_else(
                    || "延迟 —".to_owned(),
                    |sample| format!("{} ms", sample.elapsed.as_millis()),
                ),
            muted(),
            30,
            Some(StatusAction::Status),
        ),
        Item::Dc => (
            app.metrics
                .dc_id
                .filter(|_| app.connection == ConnectionStatus::Online)
                .map_or_else(|| "DC —".to_owned(), |dc| format!("DC {dc}")),
            muted(),
            20,
            Some(StatusAction::Status),
        ),
        Item::Position => {
            let text = if app.active_chat_id.is_none() {
                String::new()
            } else if app.message_scroll == 0 {
                "最新".to_owned()
            } else if app.new_messages_while_scrolled > 0 {
                format!("+{} 条新消息", app.new_messages_while_scrolled)
            } else {
                format!("↑{} 行", app.message_scroll)
            };
            (text, muted(), 40, Some(StatusAction::Latest))
        }
        Item::Message => {
            let (text, color, priority) = message_metadata(app)?;
            (text, color, priority, None)
        }
        Item::Notifications => (app.focused_mute_label()?, muted(), 35, None),
        Item::Context => (context(app, narrow), muted(), 90, None),
    };
    if text.is_empty() {
        return None;
    }
    let style = if item == Item::Mode {
        Style::default()
            .bg(if app.mode == Mode::Compose {
                success()
            } else {
                accent()
            })
            .fg(selected_text())
            .bold()
    } else {
        Style::default().fg(color)
    };
    Some(Segment {
        text,
        style,
        priority,
        right,
        action,
    })
}

fn connection(app: &AppState) -> (String, Color, u8) {
    let (label, color) = match app.connection {
        ConnectionStatus::Connecting => ("连接中".to_owned(), warning()),
        ConnectionStatus::Online => match sync_label(app) {
            Some(label) => (label, warning()),
            None => ("在线".to_owned(), success()),
        },
        ConnectionStatus::Reconnecting => ("重连中".to_owned(), warning()),
        ConnectionStatus::Offline => ("离线".to_owned(), danger()),
    };
    (label, color, 80)
}

fn unread(app: &AppState) -> String {
    match app.unread_totals() {
        (_, 0) => String::new(),
        (0, chats) => format!("{chats} 个聊天有未读"),
        (messages, chats) => format!("{messages} 条未读 · {chats} 个聊天"),
    }
}

/// "updating" while the worker recovers missed updates, as official clients
/// show; the counts are the channels still queued and messages recovered.
fn sync_label(app: &AppState) -> Option<String> {
    let sync = app.sync;
    if sync.is_idle() {
        return app.refreshing_dialogs().then(|| "正在更新聊天".to_owned());
    }
    let mut parts = vec!["更新中".to_owned()];
    if sync.channels > 0 {
        parts.push(format!("{} 个聊天", sync.channels));
    }
    if sync.messages > 0 {
        parts.push(format!("{} 条消息", sync.messages));
    }
    Some(parts.join(" · "))
}

fn selected_context(app: &AppState) -> Option<String> {
    if app.mode == Mode::Navigate
        && app.focus == Focus::Conversation
        && app.selected_message.is_some()
    {
        let hint = |action| app.keymap.hint(Context::Conversation, action);
        let message = app.inspected_message()?;
        let mut hints = Vec::new();
        if app.has_newer_history() {
            hints.push(format!("{} 继续", hint("message_down")));
            hints.push(format!("{} 最新", hint("latest")));
        }
        if app.message_actions(message).get(app.selected_action) == Some(&MessageAction::Reply) {
            hints.push(format!("{} 原消息", hint("open")));
        }
        match app.message_actions(message).get(app.selected_action) {
            Some(MessageAction::Reactions) => hints.push(format!("{} 回应", hint("open"))),
            Some(MessageAction::Poll) => hints.push(format!("{} 投票", hint("open"))),
            Some(MessageAction::Spoilers) => hints.push(format!(
                "{} {} 剧透",
                hint("open"),
                if app.spoilers_revealed(message) {
                    "隐藏"
                } else {
                    "显示"
                }
            )),
            Some(MessageAction::ExpandQuote) => hints.push(format!(
                "{} {} 引用",
                hint("open"),
                if app.quotes_expanded(message) {
                    "收起"
                } else {
                    "展开"
                }
            )),
            _ => {}
        }
        if let Some(attachment) = &message.attachment {
            if attachment.supports_preview() {
                hints.push(format!("{} 预览", hint("preview")));
            } else if attachment.opens_externally() {
                hints.push(format!("{} 打开", hint("preview")));
            }
            let manager = if cfg!(target_os = "macos") {
                "Finder"
            } else if cfg!(windows) {
                "Explorer"
            } else {
                "files"
            };
            hints.push(format!("{} {manager}", hint("reveal")));
        }
        hints.push(format!("{} 回复", hint("compose")));
        if message.id > 0 && !message.text.is_empty() {
            hints.push(format!("{} 复制", hint("copy_text")));
        }
        if message.id > 0 {
            hints.push(format!("{} 转发", hint("forward_message")));
        }
        if message.outgoing && message.id > 0 {
            hints.push(format!("{} 编辑", hint("edit_message")));
        }
        if hints.len() == 1 {
            hints.push(format!("{} 清除", hint("cancel")));
        }
        return Some(hints.join(" · "));
    }
    None
}

#[allow(clippy::too_many_lines)]
fn context(app: &AppState, narrow: bool) -> String {
    if app.mode == Mode::Reactions {
        let hint = |action| app.keymap.hint(Context::Reactions, action);
        if narrow {
            return format!("{} 切换 · {} 关闭", hint("open"), hint("cancel"));
        }
        return format!(
            "{} 切换 · {} 移除我的 · {} 刷新 · {} 关闭",
            hint("open"),
            hint("clear_reactions"),
            hint("refresh"),
            hint("cancel")
        );
    }

    if app.mode == Mode::Stickers {
        let hint = |action| app.keymap.hint(Context::Stickers, action);
        if narrow {
            return format!("{} 发送 · {} 关闭", hint("open"), hint("cancel"));
        }
        return format!(
            "{} 发送 · {}/{} 贴纸包 · {} 刷新 · {} 关闭",
            hint("open"),
            hint("sticker_set_previous"),
            hint("sticker_set_next"),
            hint("refresh"),
            hint("cancel")
        );
    }

    if app.mode == Mode::Poll {
        let hint = |action| app.keymap.hint(Context::Poll, action);
        if narrow {
            return format!("{} 投票 · {} 关闭", hint("send"), hint("cancel"));
        }
        return format!(
            "{} 选择 · {} 投票 · {} 撤回 · {} 刷新 · {} 关闭",
            hint("toggle_poll_answer"),
            hint("send"),
            hint("retract_vote"),
            hint("refresh"),
            hint("cancel")
        );
    }
    if app.mode == Mode::ForwardPrompt {
        return format!(
            "{} 转发 · {} 取消",
            app.keymap.hint(Context::Forward, "send"),
            app.keymap.hint(Context::Forward, "cancel")
        );
    }
    if app.mode == Mode::ChatInfo {
        let hint = |action| app.keymap.hint(Context::Overlay, action);
        return format!(
            "{}/{} 滚动 · {} 刷新 · {} 关闭",
            hint("up"),
            hint("down"),
            hint("refresh"),
            hint("cancel")
        );
    }
    if app.mode == Mode::Invite {
        let hint = |action| app.keymap.hint(Context::Overlay, action);
        return format!(
            "{}/{} 选择 · {} 确认 · {} 关闭",
            hint("up"),
            hint("down"),
            hint("open"),
            hint("cancel")
        );
    }
    if app.mode == Mode::DeletePrompt {
        let hint = |action| app.keymap.hint(Context::Overlay, action);
        return format!(
            "{}/{} 范围 · {} 确认 · {} 关闭",
            hint("up"),
            hint("down"),
            hint("open"),
            hint("cancel")
        );
    }
    if app.mode == Mode::Edit {
        let hint = |action| app.keymap.hint(Context::Edit, action);
        return format!(
            "{} 保存 · {} 保留/关闭 · {} 丢弃",
            hint("send"),
            hint("cancel"),
            hint("discard_edit")
        );
    }
    if app.mode == Mode::Help {
        return if app.help.editing {
            format!(
                "{} 保留筛选 · {} 清除搜索",
                app.keymap.hint(Context::Input, "open"),
                app.keymap.hint(Context::Input, "cancel")
            )
        } else {
            format!(
                "{} 搜索快捷键 · {} 关闭/清除",
                app.keymap.hint(Context::Help, "filter"),
                app.keymap.hint(Context::Help, "cancel")
            )
        };
    }
    if app.mode == Mode::Status {
        return format!(
            "{}/{} 滚动 · {} 关闭",
            app.keymap.hint(Context::Overlay, "up"),
            app.keymap.hint(Context::Overlay, "down"),
            app.keymap.hint(Context::Overlay, "cancel")
        );
    }
    if app.mode == Mode::Command {
        let hint = |action| app.keymap.hint(Context::Command, action);
        return format!(
            "{} 补全 · {} 执行 · {} 取消",
            hint("complete_next"),
            hint("open"),
            hint("cancel")
        );
    }
    if app.mode == Mode::Compose
        && let Some(reason) = app.active_chat_id.and_then(|id| app.draft_restriction(id))
    {
        return format!("{reason} · :info");
    }
    if app.status_message.is_some() {
        return String::new();
    }
    if app.mode == Mode::Compose {
        let hint = |action| app.keymap.hint(Context::Compose, action);
        return format!("{} 发送 · {} 关闭", hint("send"), hint("cancel"));
    }
    if app.mode == Mode::Navigate
        && app.focus == Focus::Conversation
        && app
            .active_chat_id
            .is_some_and(|chat_id| app.chat_is_read_only(chat_id))
    {
        let hint = |action| app.keymap.hint(Context::Conversation, action);
        return format!(
            "只读频道 · {} 评论 · {} 预览 · {} 命令 · {} 帮助",
            hint("open"),
            hint("preview"),
            hint("command"),
            hint("help")
        );
    }
    if let Some(hint) = selected_context(app) {
        return hint;
    }
    if let Some(version) = app.available_update() {
        return format!("发现新版本 {version}（本分支请勿更新）");
    }
    if app.mode != Mode::Navigate {
        return String::new();
    }
    let context = if app.focus == Focus::Chats {
        Context::Chats
    } else {
        Context::Conversation
    };
    if app.focus == Focus::Conversation && app.has_newer_history() {
        return format!(
            "{} 继续 · {} 最新 · {} 命令",
            app.keymap.hint(context, "message_down"),
            app.keymap.hint(context, "latest"),
            app.keymap.hint(context, "command")
        );
    }
    let back = if app.sidebar_hidden {
        format!(
            "{} 聊天 · ",
            app.keymap.hint(Context::Conversation, "toggle_sidebar")
        )
    } else if narrow && app.narrow_conversation {
        format!(
            "{} 聊天 · ",
            app.keymap.hint(Context::Conversation, "cancel")
        )
    } else if app.focus == Focus::Chats && app.folders.len() > 1 {
        format!(
            "{} {} 分类 · ",
            app.keymap.hint(Context::Chats, "folder_previous"),
            app.keymap.hint(Context::Chats, "folder_next")
        )
    } else {
        String::new()
    };
    format!(
        "{back}{} 命令 · {} 帮助",
        app.keymap.hint(context, "command"),
        app.keymap.hint(context, "help")
    )
}

fn message_metadata(app: &AppState) -> Option<(String, Color, u8)> {
    use chrono::{Datelike, Local};
    let message = app.inspected_message()?;
    let timestamp = message.timestamp.with_timezone(&Local);
    let now = Local::now();
    let mut parts = Vec::new();
    if app.settings().show_message_ids {
        parts.push(format!("#{}", message.id));
    }
    parts.push(
        timestamp
            .format(if timestamp.date_naive() == now.date_naive() {
                "%H:%M"
            } else if timestamp.year() == now.year() {
                "%m-%d %H:%M"
            } else {
                "%Y-%m-%d %H:%M"
            })
            .to_string(),
    );
    if let Some(summary) = &message.reactions {
        parts.push(super::reactions::status(summary));
    }
    if let Some(poll) = &message.poll {
        parts.push(super::polls::status(poll));
    }
    let mut color = muted();
    if message.outgoing {
        let (state, tone) = match message.delivery {
            Delivery::Pending => ("发送中", warning()),
            Delivery::Sent => ("已发送", muted()),
            Delivery::Read => ("已读", success()),
            Delivery::Failed => ("失败", danger()),
        };
        color = tone;
        parts.push(state.to_owned());
    }
    if message
        .mention
        .as_ref()
        .is_some_and(|mention| mention.unread)
    {
        parts.push("@ 未读提及".to_owned());
        color = accent();
    }
    if let Some(edited) = message.edited_at {
        parts.push(format!(
            "已编辑 {}",
            edited.with_timezone(&Local).format("%H:%M")
        ));
    }
    if message.pinned {
        parts.push(format!(
            "{} 已置顶",
            super::icons::Icons(app.keymap.nerd_font).pin()
        ));
    }
    if let Some(reply) = &message.reply_to {
        parts.push(format!("回复 #{}", reply.message_id));
        let status = app.reply_preview_status(reply);
        if !status.is_empty() {
            parts.push(status.to_owned());
        }
    }
    if let Some(attachment) = &message.attachment {
        // Actual filenames matter; Telegram's generated photo.jpg does not.
        if let Some(name) = &attachment.file_name
            && !(attachment.kind == crate::model::AttachmentKind::Photo && name == "photo.jpg")
        {
            parts.push(name.clone());
        }
        if let Some(size) = attachment.size {
            parts.push(super::transcript::human_size(size));
        }
        match app.attachment_state(message.chat_id, message.id) {
            AttachmentState::Downloading => parts.push("下载中".to_owned()),
            AttachmentState::Downloaded => parts.push("已下载".to_owned()),
            AttachmentState::Ready => {}
        }
        if let Some(preview) = app.media_previews.get(&(message.chat_id, message.id))
            && !preview.status.is_empty()
        {
            parts.push(preview.status.clone());
        }
    }
    Some((parts.join(" · "), color, 90))
}
