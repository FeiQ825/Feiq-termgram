use super::{
    AppState, Clear, Constraint, Frame, Layout, List, ListItem, ListState, Local, Modifier,
    Paragraph, Position, Rect, Style, Wrap, centered, clamp_u16, danger, muted, pane_block,
    spinner, truncate_cells, wrapped_height,
};
use crate::app::search::{Results, Source};
use crate::keymap::Context;

pub(super) fn render_search(frame: &mut Frame<'_>, area: Rect, app: &AppState) {
    let popup = centered(
        area,
        area.width.min(110),
        area.height.saturating_sub(2).max(8),
    );
    frame.render_widget(Clear, popup);
    let source = if app.search.is_mentions() {
        "未读提及"
    } else if app.search.is_cloud() {
        "Telegram 云端搜索"
    } else {
        "本机搜索"
    };
    let block = pane_block(format!(" {source} · {} ", app.search.scope_label), true);
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    let coverage = coverage_label(app);
    let rows = Layout::vertical([
        Constraint::Length(if app.search.is_mentions() { 0 } else { 3 }),
        Constraint::Length(wrapped_height(&coverage, inner.width).clamp(2, 4)),
        Constraint::Min(1),
        Constraint::Length(3),
    ])
    .split(inner);
    let input = &app.search.query;
    let scroll = input
        .cursor_display_width()
        .saturating_sub(usize::from(rows[0].width.saturating_sub(3)));
    if !app.search.is_mentions() {
        frame.render_widget(
            Paragraph::new(input.value())
                .scroll((0, clamp_u16(scroll)))
                .block(pane_block(
                    if app.search.is_cloud() {
                        " 关键词 "
                    } else {
                        " 正则 "
                    }
                    .to_owned(),
                    app.search.editing,
                )),
            rows[0],
        );
    }
    if app.search.editing {
        frame.set_cursor_position(Position::new(
            rows[0].x + 1 + clamp_u16(input.cursor_display_width().saturating_sub(scroll)),
            rows[0].y + 1,
        ));
    }
    frame.render_widget(
        Paragraph::new(coverage)
            .wrap(Wrap { trim: true })
            .style(Style::default().fg(if app.search.error.is_some() {
                danger()
            } else {
                muted()
            })),
        rows[1],
    );
    let height = usize::from(rows[2].height).max(1);
    let start = app.search.selected.saturating_add(1).saturating_sub(height);
    let messages = app.search.page.as_ref().map_or(&[][..], Results::messages);
    let items: Vec<_> = messages
        .iter()
        .skip(start)
        .take(height)
        .map(|message| result_row(message, app, usize::from(rows[2].width.saturating_sub(2))))
        .collect();
    let items = if items.is_empty() && app.search.page.is_some() && !app.search.loading {
        vec![ListItem::new(if app.search.is_mentions() {
            "没有未读提及"
        } else if app.search.is_cloud() {
            "Telegram 上没有匹配"
        } else {
            "缓存范围内没有匹配"
        })]
    } else {
        items
    };
    let mut state = ListState::default()
        .with_selected((!messages.is_empty()).then_some(app.search.selected.saturating_sub(start)));
    frame.render_stateful_widget(
        List::new(items)
            .highlight_symbol("› ")
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED)),
        rows[2],
        &mut state,
    );
    render_hints(frame, rows[3], app);
}

fn render_hints(frame: &mut Frame<'_>, area: Rect, app: &AppState) {
    let hint = |action| app.keymap.hint(Context::Search, action);
    if app.search.is_mentions() {
        frame.render_widget(
            Paragraph::new(format!(
                "{} 打开 · {} 关闭\n{} 刷新\n{} 上一页 · {} 下一页",
                hint("open"),
                hint("cancel"),
                hint("refresh"),
                hint("search_previous"),
                hint("search_more"),
            ))
            .style(Style::default().fg(muted())),
            area,
        );
        return;
    }
    frame.render_widget(
        Paragraph::new(format!(
            "{} {} · {} 关闭\n{} · {} 编辑\n{} 上一页 · {} 下一页",
            hint("open"),
            if app.search.editing {
                "搜索"
            } else {
                "打开"
            },
            hint("cancel"),
            if app.search.is_cloud() {
                ":search --cloud 可修改搜索条件".to_owned()
            } else {
                format!("{} 搜索范围", hint("search_scope"))
            },
            hint("search_query"),
            hint("search_previous"),
            hint("search_more")
        ))
        .style(Style::default().fg(muted())),
        area,
    );
}

fn coverage_label(app: &AppState) -> String {
    if let Some(error) = &app.search.error {
        error.clone()
    } else if app.search.loading {
        format!(
            "{} {}…",
            spinner(app.tick),
            if app.search.is_cloud() {
                "正在从 Telegram 加载"
            } else {
                "正在搜索本机缓存"
            }
        )
    } else if let Some(Results::Local(page)) = &app.search.page {
        let date = |time: Option<i64>| {
            time.and_then(|time| chrono::DateTime::from_timestamp(time, 0))
                .map_or_else(
                    || "—".to_owned(),
                    |date| date.format("%Y-%m-%d").to_string(),
                )
        };
        format!(
            "已缓存 {} 条消息 · {} 至 {}（UTC）· 第 {} 页 · {} 条结果{}",
            page.cached_messages,
            date(page.oldest),
            date(page.newest),
            app.search.page_number,
            page.messages.len(),
            if page.next.is_some() {
                " · 还有更多"
            } else {
                ""
            }
        )
    } else if app.search.is_mentions() {
        app.search.page.as_ref().map_or_else(
            || "这里显示提及和回复；按刷新从 Telegram 加载。".to_owned(),
            |page| {
                let Results::Cloud(page) = page else {
                    unreachable!("mentions come from Telegram")
                };
                format!(
                    "搜索时有 {} 条未读 · 第 {} 页 · 显示 {} 条",
                    page.total,
                    app.search.page_number,
                    page.messages.len()
                )
            },
        )
    } else if let Source::Cloud { filters, .. } = &app.search.source {
        let coverage = if let Some(Results::Cloud(page)) = &app.search.page {
            format!(
                "Telegram：共 {} 条匹配 · 第 {} 页 · {} 条结果{}",
                page.total,
                app.search.page_number,
                page.messages.len(),
                if page.next.is_some() {
                    " · 还有更多"
                } else {
                    ""
                }
            )
        } else {
            "在 Telegram 云端搜索这个聊天；文字使用 Telegram 的搜索语法。".to_owned()
        };
        let filters = filters.label();
        if filters.is_empty() {
            coverage
        } else {
            format!("{coverage}\n{filters}")
        }
    } else {
        "只搜索本机已缓存的文字，更早未缓存的历史不在范围内。".to_owned()
    }
}

fn result_row(message: &crate::model::Message, app: &AppState, width: usize) -> ListItem<'static> {
    let title = app
        .chats
        .iter()
        .find(|chat| chat.id == message.chat_id)
        .map_or("未知", |chat| chat.title.as_str());
    ListItem::new(truncate_cells(
        &format!(
            "{} · {} · {} · {}",
            title,
            crate::model::sanitize_terminal_line(&message.sender),
            message
                .timestamp
                .with_timezone(&Local)
                .format("%m-%d %H:%M"),
            crate::model::sanitize_terminal_line(&message.preview_text())
        ),
        width,
    ))
}
