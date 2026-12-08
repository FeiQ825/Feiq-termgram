use super::{
    AppState, Clear, Frame, Paragraph, Rect, Style, centered, muted, pane_block, wrap_cells,
};
use crate::{chat_info::Content, event::ConnectionStatus};
use ratatui::text::Line;

pub(super) fn render(frame: &mut Frame<'_>, area: Rect, app: &mut AppState) {
    let Some(id) = app.chat_info.view else {
        return;
    };
    let popup = centered(
        area,
        area.width.saturating_sub(2).min(86),
        area.height.saturating_sub(3).min(25),
    );
    frame.render_widget(Clear, popup);
    let block = pane_block(" 聊天信息 ".to_owned(), true);
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    let mut lines = vec![format!("聊天 ID：{id}")];
    let now = chrono::Utc::now().timestamp();
    if let Some(entry) = app.chat_info.entries.get(&id) {
        if let Some(info) = &entry.info {
            lines.push(info.title.clone());
            if let Some(username) = &info.username {
                lines.push(format!("@{username}"));
            }
            lines.push(format!("你的身份：{}", info.role));
            if let Some(members) = info.members {
                lines.push(format!("成员：{members}"));
            }
            lines.push(info.about.clone());
            lines.push(String::new());
            for (label, content) in [
                ("文字", Content::Text),
                ("图片", Content::Photo),
                ("文件", Content::File),
            ] {
                lines.push(format!(
                    "{label}: {}",
                    info.restriction(content, now)
                        .unwrap_or_else(|| "按已知权限允许".to_owned())
                ));
            }
            if info.slow_seconds > 0 {
                lines.push(format!("慢速模式：每 {} 秒一条", info.slow_seconds));
            }
            lines.push(format!(
                "详情获取于 {} 秒前{}",
                entry.at.elapsed().as_secs(),
                if app.connection == ConnectionStatus::Online {
                    ""
                } else {
                    " · 离线"
                }
            ));
        }
        if let Some(error) = &entry.error {
            lines.push(error.clone());
        }
    } else {
        lines.push(
            if app.connection == ConnectionStatus::Online {
                "正在加载聊天详情…"
            } else {
                "连接 Telegram 后获取详情"
            }
            .to_owned(),
        );
    }
    if let Some(chat) = app.chats.iter().find(|c| c.id == id) {
        lines.push(crate::notifications::mute_label(
            chat.membership.mute_until,
            now,
        ));
    }
    lines.push("Telegram checks current permissions when sending. Drafts are kept when sending is restricted.".to_owned());
    let wrapped: Vec<Line<'static>> = lines
        .iter()
        .flat_map(|line| wrap_cells(line, usize::from(inner.width.max(1))))
        .map(Line::from)
        .collect();
    app.chat_info.scroll = app
        .chat_info
        .scroll
        .min(wrapped.len().saturating_sub(usize::from(inner.height)));
    frame.render_widget(
        Paragraph::new(wrapped)
            .style(Style::default().fg(muted()))
            .scroll((u16::try_from(app.chat_info.scroll).unwrap_or(u16::MAX), 0)),
        inner,
    );
}
