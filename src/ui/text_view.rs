//! Full-screen read-only text file viewer.
use super::{accent, clamp_u16, muted, truncate_cells};
use crate::app::AppState;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};

pub(super) fn render(frame: &mut Frame<'_>, area: Rect, app: &mut AppState) {
    let Some(view) = app.text_view.as_ref() else {
        return;
    };
    frame.render_widget(Clear, area);
    let block = Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent()))
        .title(format!(" {} ", view.title));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let rows = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).split(inner);
    let height = usize::from(rows[0].height.max(1));
    let scroll = view.scroll.min(view.lines.len().saturating_sub(height));
    let lines = view
        .lines
        .iter()
        .skip(scroll)
        .take(height)
        .map(|line| Line::from(Span::styled(line.clone(), Style::default())))
        .collect::<Vec<_>>();
    frame.render_widget(Paragraph::new(lines), rows[0]);
    let footer = format!(
        " {} 滚动 · {} 顶部 · {} 底部 · {} 关闭",
        "↑/↓", "g", "G", "Esc"
    );
    frame.render_widget(
        Paragraph::new(truncate_cells(&footer, usize::from(rows[1].width.max(1))))
            .style(Style::default().fg(muted())),
        rows[1],
    );
    let _ = clamp_u16;
}
