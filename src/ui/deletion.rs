use super::{
    AppState, Clear, Constraint, Frame, Layout, List, ListItem, ListState, Paragraph, Rect, Style,
    Wrap, centered, danger, muted, pane_block,
};
use ratatui::text::{Line, Span};

pub(super) fn render(frame: &mut Frame<'_>, area: Rect, app: &AppState) {
    let Some(prompt) = &app.deletion.prompt else {
        return;
    };
    let popup = centered(
        area,
        area.width.saturating_sub(2).min(76),
        area.height.saturating_sub(3).min(13),
    );
    frame.render_widget(Clear, popup);
    let block = pane_block(
        format!(" 删除 #{} · {} ", prompt.message, prompt.title),
        true,
    );
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    let rows = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .split(inner);
    let preview = prompt.plan.as_ref().map_or_else(
        || "正在加载消息和可选范围…".to_owned(),
        |plan| {
            let message = &plan.message;
            let body = message.preview_text();
            format!(
                "{} · {}\n{}",
                message.sender,
                message.timestamp.format("%Y-%m-%d %H:%M UTC"),
                body
            )
        },
    );
    frame.render_widget(
        Paragraph::new(preview)
            .wrap(Wrap { trim: false })
            .style(Style::default().fg(muted())),
        rows[0],
    );
    let mut options = vec![ListItem::new("取消")];
    if let Some(plan) = &prompt.plan {
        options.extend(
            plan.scopes
                .iter()
                .map(|scope| ListItem::new(scope.label()).style(Style::default().fg(danger()))),
        );
    }
    let mut selection = ListState::default().with_selected(Some(prompt.selected));
    frame.render_stateful_widget(
        List::new(options)
            .highlight_symbol("› ")
            .highlight_style(Style::default().reversed()),
        rows[1],
        &mut selection,
    );
    let notice = prompt
        .error
        .as_deref()
        .unwrap_or(if app.deletion_pending() {
            "等待 Telegram 响应…"
        } else {
            "删除后无法撤销。确认前请选择范围。"
        });
    frame.render_widget(
        Paragraph::new(vec![Line::from(Span::styled(
            notice,
            Style::default().fg(muted()),
        ))])
        .wrap(Wrap { trim: true }),
        rows[2],
    );
}
