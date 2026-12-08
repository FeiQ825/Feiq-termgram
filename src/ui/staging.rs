//! Draft review uses the same table and asynchronous image renderer as chats.
use super::{
    accent, clamp_u16, muted, pane_block, transcript::human_size, truncate_cells, warning,
};
use crate::{
    app::AppState,
    keymap::Context,
    media::{MediaSlot, MediaSource},
    model::sanitize_terminal_line,
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect, Size},
    style::Style,
    text::Line,
    widgets::{Cell, Clear, Paragraph, Row, Table, TableState},
};
use unicode_width::UnicodeWidthStr;

#[allow(clippy::too_many_lines)]
pub(super) fn render(frame: &mut Frame<'_>, area: Rect, app: &mut AppState) {
    app.media_slots.clear();
    frame.render_widget(Clear, area);
    let rows = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(u16::from(app.status_message.is_some())),
        Constraint::Length(1),
    ])
    .split(area);
    let count = app.draft_attachments().len();
    let chat = app.active_chat().map_or("对话", |chat| chat.title.as_str());
    let block = pane_block(format!(" {chat} · {count} 个附件 "), true);
    let inner = block.inner(rows[0]);
    frame.render_widget(block, rows[0]);
    let selected = app.attachment_draft.selected.min(count.saturating_sub(1));
    if app.attachment_draft.preview {
        if let Some(file) = app.draft_attachments().get(selected) {
            let path = file.path.clone();
            app.media_slots.push(MediaSlot {
                source: MediaSource::File(path),
                viewport: inner,
                offset: 0,
                size: Size::new(inner.width, inner.height),
            });
        }
    } else if count == 0 {
        frame.render_widget(
            Paragraph::new(if app.preparing_attachments() {
                "正在准备文件…"
            } else {
                "还没有附件。添加文件后，发送前可以在这里检查。"
            })
            .style(Style::default().fg(muted())),
            inner,
        );
    } else {
        let start = selected
            .saturating_add(1)
            .saturating_sub(usize::from(inner.height));
        let end = count.min(start + usize::from(inner.height));
        let items = app.draft_attachments()[start..end]
            .iter()
            .map(|file| {
                let name = file.path.file_name().unwrap_or_default().to_string_lossy();
                Row::new([
                    Cell::from(truncate_cells(
                        &sanitize_terminal_line(&name),
                        usize::from(inner.width.saturating_sub(22)),
                    )),
                    Cell::from(if file.as_photo { "图片" } else { "文件" })
                        .style(Style::default().fg(accent())),
                    Cell::from(Line::from(human_size(file.size)).alignment(Alignment::Right))
                        .style(Style::default().fg(muted())),
                ])
            })
            .collect::<Vec<_>>();
        let table = Table::new(
            items,
            [
                Constraint::Min(1),
                Constraint::Length(5),
                Constraint::Length(10),
            ],
        )
        .column_spacing(1)
        .row_highlight_style(Style::default().reversed())
        .highlight_symbol("› ");
        frame.render_stateful_widget(
            table,
            inner,
            &mut TableState::default().with_selected(selected - start),
        );
        app.attachment_draft.hit_regions = (start..end)
            .map(|index| {
                (
                    inner.x,
                    inner.right(),
                    inner.y.saturating_add(clamp_u16(index - start)),
                    index,
                )
            })
            .collect();
    }
    if let Some(notice) = &app.status_message {
        frame.render_widget(
            Paragraph::new(notice.as_str()).style(Style::default().fg(warning())),
            rows[1],
        );
    }
    let hint = |action| app.keymap.hint(Context::Attachments, action);
    let close = format!("{} 返回", hint("cancel"));
    let footer = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(clamp_u16(close.width() + 1)),
    ])
    .split(rows[2]);
    let controls = if app.attachment_draft.preview {
        format!("{} 显示", hint("reveal"))
    } else if area.width < 72 {
        format!(
            "{} 说明 · {} 添加 · {} 帮助",
            hint("compose"),
            hint("attach"),
            hint("help")
        )
    } else {
        format!(
            "{} 添加 · {} 粘贴 · {} 图片/文件 · {} 移除 · {} 预览 · {} 说明 · {} 帮助",
            hint("attach"),
            hint("paste_clipboard"),
            hint("attachment_format"),
            hint("remove_attachment"),
            hint("preview"),
            hint("compose"),
            hint("help")
        )
    };
    frame.render_widget(
        Paragraph::new(controls).style(Style::default().fg(muted())),
        footer[0],
    );
    frame.render_widget(
        Paragraph::new(close)
            .style(Style::default().fg(muted()))
            .alignment(Alignment::Right),
        footer[1],
    );
}

pub(super) fn composer_summary(frame: &mut Frame<'_>, inner: Rect, app: &mut AppState) -> Rect {
    if app.preparing_attachments() || !app.draft_attachments().is_empty() {
        let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(1)]).split(inner);
        let label = if app.preparing_attachments() {
            "正在准备附件…".to_owned()
        } else {
            format!("{} 附件 · 点击管理", app.draft_attachments().len())
        };
        frame.render_widget(
            Paragraph::new(label).style(Style::default().fg(accent())),
            rows[0],
        );
        app.set_composer_attachment_region(Some((
            rows[0].x,
            rows[0].right(),
            rows[0].y,
            rows[0].bottom(),
        )));
        rows[1]
    } else {
        app.set_composer_attachment_region(None);
        inner
    }
}
