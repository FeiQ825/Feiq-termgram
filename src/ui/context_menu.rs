//! Compact right-click action menu.
use super::{accent, clamp_u16, muted, selected_text, truncate_cells};
use crate::app::AppState;
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};
use unicode_width::UnicodeWidthStr;

pub(super) fn render(frame: &mut Frame<'_>, area: Rect, app: &mut AppState) {
    let Some(menu) = app.context_menu.as_ref() else {
        return;
    };
    let label_width = menu
        .items
        .iter()
        .map(|item| UnicodeWidthStr::width(item.label.as_str()))
        .max()
        .unwrap_or(8);
    let width = u16::try_from(label_width.saturating_add(6))
        .unwrap_or(30)
        .max(24)
        .min(area.width);
    let height = u16::try_from(menu.items.len())
        .unwrap_or(1)
        .saturating_add(2)
        .min(area.height);
    let x = menu.x.min(area.right().saturating_sub(width)).max(area.x);
    let y = menu.y.min(area.bottom().saturating_sub(height)).max(area.y);
    let popup = Rect::new(x, y, width, height);
    frame.render_widget(Clear, popup);
    let block = Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(accent()))
        .title(format!(" {} ", menu.title));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    let lines = menu
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let selected = index == menu.selected;
            let prefix = if selected { "› " } else { "  " };
            let width = usize::from(inner.width.saturating_sub(2));
            let label = truncate_cells(&item.label, width);
            Line::from(Span::styled(
                format!("{prefix}{label}"),
                if selected {
                    Style::default().fg(selected_text()).bg(accent()).bold()
                } else {
                    Style::default().fg(muted())
                },
            ))
        })
        .collect::<Vec<_>>();
    let regions = (0..menu.items.len())
        .map(|index| {
            (
                inner.x,
                inner.right(),
                inner.y.saturating_add(clamp_u16(index)),
                index,
            )
        })
        .collect();
    if let Some(menu) = app.context_menu.as_mut() {
        menu.hit_regions = regions;
    }
    frame.render_widget(Paragraph::new(lines), inner);
}
