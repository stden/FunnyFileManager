//! Purpose: Footer action buttons for the Christmas & New Year effects studio modal.

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Paragraph,
    Frame,
};

use super::{ACTIVE_BG, GOLD_FG, TEXT_FG};
use crate::mouse::DialogMouse;

pub(super) fn render(f: &mut Frame<'_>, tracker: &mut DialogMouse, inner: Rect) {
    let y = inner.y.saturating_add(inner.height.saturating_sub(1));
    tracker.buttons_y = y;
    tracker.buttons.clear();
    let labels = ["[ Burst ✦ ]", "[ Intensity ]", "[ Done ]"];
    let total: usize = labels.iter().map(|s| s.chars().count()).sum::<usize>() + 4;
    let mut x = inner.x.saturating_add(
        inner
            .width
            .saturating_sub(u16::try_from(total).unwrap_or(0))
            / 2,
    );
    for (idx, label) in labels.iter().enumerate() {
        let len = u16::try_from(label.chars().count()).unwrap_or(0);
        let btn_style = if idx == 0 {
            Style::default()
                .fg(Color::Rgb(20, 24, 30))
                .bg(GOLD_FG)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(TEXT_FG).bg(ACTIVE_BG)
        };
        f.render_widget(
            Paragraph::new(*label).style(btn_style),
            Rect::new(x, y, len, 1),
        );
        tracker.buttons.push((idx, x, x.saturating_add(len)));
        x = x.saturating_add(len).saturating_add(2);
    }
}
