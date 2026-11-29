pub mod about;
pub mod content_select;
pub mod decks;
pub mod menu;
pub mod review;
pub mod search;
pub mod stats;
pub mod study_mode;

use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

use crate::ui::app_state::{AppState, Screen};

pub fn render_app(f: &mut Frame, state: &AppState) {
    state.pending_kitty_image.replace(None);

    match state.current_screen {
        Screen::Menu => menu::render_menu(f, state),
        Screen::SelectMode => study_mode::render_study_mode(f, state),
        Screen::SelectContent => content_select::render_content_select(f, state),
        Screen::Review | Screen::Evaluation => review::render_review(f, state),
        Screen::Decks => decks::render_decks(f, state),
        Screen::Search => search::render_search(f, state),
        Screen::Stats => stats::render_stats(f, state),
        Screen::About => about::render_about(f, state),
    }

    // Render toast notification if active (lasts 3 seconds)
    if let Some((msg, time)) = &state.toast {
        if time.elapsed().as_secs() < 3 {
            let area = f.area();
            let toast_area = Rect::new(
                area.width.saturating_sub(50) / 2,
                area.height.saturating_sub(4),
                50.min(area.width),
                3,
            );

            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD))
                .style(Style::default().bg(Color::Rgb(0x21, 0x1b, 0x20)));

            let p = Paragraph::new(Span::styled(
                format!(" ✨ {} ", msg),
                Style::default().fg(state.theme.fg).add_modifier(Modifier::BOLD),
            ))
            .alignment(Alignment::Center)
            .block(block);

            f.render_widget(Clear, toast_area);
            f.render_widget(p, toast_area);
        }
    }
}
