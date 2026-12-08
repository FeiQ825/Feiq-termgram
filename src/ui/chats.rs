//! Aligned semantic columns using Ratatui's Table; no custom table layout engine.
use super::{accent, clamp_u16, icons::Icons, muted, pane_block, selected_text, truncate_cells};
use crate::{
    app::{AppState, Focus, Mode},
    appearance::Target,
};
use chrono::Local;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Cell, HighlightSpacing, Paragraph, Row, Table, TableState},
};
use unicode_width::UnicodeWidthStr;

pub(super) fn render(frame: &mut Frame<'_>, area: Rect, app: &mut AppState) {
    app.set_chat_pane_region((area.x, area.right(), area.y, area.bottom()));
    let focused = app.focus == Focus::Chats && app.mode != Mode::Compose;
    let icons = Icons(app.keymap.nerd_font);
    let folder = app.folders.iter().find(|folder| folder.id == app.folder_id);
    let title = if app.mode == Mode::Filter {
        format!("搜索：{}", app.filter.value())
    } else {
        format!(
            "{}{}",
            icons.folder(app.folder_id),
            folder.map_or("聊天", |folder| folder.title.as_str())
        )
    };
    let block = pane_block(
        format!(
            " {} ",
            truncate_cells(&title, usize::from(area.width.saturating_sub(4)))
        ),
        focused,
    )
    .title_style(Style::default().fg(app.color(Target::Folder(app.folder_id))));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let tabs = [
        (0, "全部"),
        (crate::folders::Folder::UNREAD_ID, "未读"),
        (crate::folders::Folder::DIRECT_ID, "私聊"),
        (crate::folders::Folder::GROUPS_ID, "群组"),
        (crate::folders::Folder::CHANNELS_ID, "频道"),
    ];
    let show_tabs = inner.height >= 2 && inner.width >= 12;
    let list = if show_tabs {
        let tab_row = Rect::new(inner.x, inner.y, inner.width, 1);
        let mut spans = Vec::new();
        let mut regions = Vec::new();
        let mut column = inner.x;
        for (id, label) in tabs {
            let text = label.to_owned();
            let width = u16::try_from(UnicodeWidthStr::width(text.as_str())).unwrap_or(1);
            let style = if id == app.folder_id {
                Style::default().fg(selected_text()).bg(accent()).bold()
            } else if focused {
                Style::default().fg(muted())
            } else {
                Style::default().fg(muted())
            };
            spans.push(Span::styled(text, style));
            regions.push((column, column.saturating_add(width), tab_row.y, id));
            column = column.saturating_add(width);
            spans.push(Span::raw(" "));
            column = column.saturating_add(1);
        }
        app.set_tab_hit_regions(regions);
        frame.render_widget(Paragraph::new(Line::from(spans)), tab_row);
        Rect::new(
            inner.x,
            inner.y.saturating_add(1),
            inner.width,
            inner.height.saturating_sub(1),
        )
    } else {
        app.set_tab_hit_regions(Vec::new());
        inner
    };

    let visible = app.filtered_chat_indices();
    if visible.is_empty() {
        app.set_chat_hit_regions(Vec::new());
        frame.render_widget(
            Paragraph::new(if app.mode == Mode::Filter {
                "没有匹配的聊天"
            } else {
                "还没有聊天"
            })
            .style(Style::default().fg(muted())),
            list,
        );
        return;
    }
    let viewport_height = usize::from(list.height);
    let selected = app.selected_chat.min(visible.len().saturating_sub(1));
    let start = selected.saturating_add(1).saturating_sub(viewport_height);
    let end = start.saturating_add(viewport_height).min(visible.len());
    // Selection marker (2), time (5), unread (4), column gaps (2).
    let title_width = usize::from(list.width.saturating_sub(13));
    let now = Local::now();
    let rows = visible[start..end]
        .iter()
        .enumerate()
        .map(|(offset, &index)| {
            row(
                app,
                &app.chats[index],
                title_width,
                focused,
                start + offset == selected,
                now,
            )
        })
        .collect::<Vec<_>>();
    let regions = (start..end)
        .enumerate()
        .map(|(offset, position)| {
            (
                list.x,
                list.right(),
                list.y.saturating_add(clamp_u16(offset)),
                position,
            )
        })
        .collect();
    app.set_chat_hit_regions(regions);
    let mut state = TableState::default().with_selected(Some(selected.saturating_sub(start)));
    let table = Table::new(
        rows,
        [
            Constraint::Min(0),
            Constraint::Length(5),
            Constraint::Length(4),
        ],
    )
    .column_spacing(1)
    .highlight_spacing(HighlightSpacing::Always)
    .row_highlight_style(Style::default().bold())
    .highlight_symbol(Span::styled(
        "› ",
        Style::default().fg(if focused { accent() } else { muted() }),
    ));
    frame.render_stateful_widget(table, list, &mut state);
}

fn row(
    app: &AppState,
    chat: &crate::model::Chat,
    title_width: usize,
    focused: bool,
    is_selected: bool,
    now: chrono::DateTime<Local>,
) -> Row<'static> {
    let icons = Icons(app.keymap.nerd_font);
    let pin = if app.chat_pin_position(chat.id).is_some() {
        format!("{} ", icons.pin())
    } else {
        String::new()
    };
    let icon = icons.chat(chat.kind);
    let mute_icon = if chat.membership.mute_until > now.timestamp() {
        icons.muted()
    } else {
        ""
    };
    let mention = if chat.membership.mentions { "@ " } else { "" };
    let title = truncate_cells(
        &chat.title,
        title_width
            .saturating_sub(icon.width() + pin.width() + mute_icon.width() + mention.width()),
    );
    let mut title_style = Style::default().fg(app.color(Target::Chat(chat.id)));
    if chat.unread > 0 || chat.membership.unread_mark || is_selected {
        title_style = title_style.bold();
    }
    if is_selected && focused {
        title_style = title_style.add_modifier(Modifier::UNDERLINED);
    }
    let count = match chat.unread {
        0 if chat.membership.unread_mark => "•".to_owned(),
        0 => String::new(),
        1..=999 => chat.unread.to_string(),
        _ => "999+".to_owned(),
    };
    Row::new([
        Cell::from(Line::from(vec![
            Span::styled(icon, Style::default().fg(muted())),
            Span::styled(pin, Style::default().fg(accent())),
            Span::styled(mute_icon, Style::default().fg(muted())),
            Span::styled(mention, Style::default().fg(accent()).bold()),
            Span::styled(title, title_style),
        ])),
        Cell::from(Line::from(chat.activity_label(now)).alignment(Alignment::Right))
            .style(Style::default().fg(app.keymap.sidebar.time_color.color())),
        Cell::from(Line::from(count).alignment(Alignment::Right)).style(
            Style::default()
                .fg(app.keymap.sidebar.unread_color.color())
                .bold(),
        ),
    ])
}
