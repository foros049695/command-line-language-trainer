use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::ui::app_state::AppState;

pub fn render_search(f: &mut Frame, state: &AppState) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top spacing
            Constraint::Length(3), // Search Input Box
            Constraint::Min(12),   // Results Box
            Constraint::Length(2), // Footer
        ])
        .split(size);

    let main_width = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(10),
            Constraint::Percentage(80),
            Constraint::Percentage(10),
        ])
        .split(size)[1];

    let search_area = Rect::new(main_width.x, chunks[1].y, main_width.width, chunks[1].height);
    let results_area = Rect::new(main_width.x, chunks[2].y, main_width.width, chunks[2].height);
    let footer_area = Rect::new(main_width.x, chunks[3].y, main_width.width, chunks[3].height);

    // 1. Search Bar
    let search_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border_active))
        .title(Span::styled(
            " 🔍 Search Words (English, Portuguese or Definition) ",
            Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD),
        ));

    let cursor = if state.is_searching { "█" } else { "" };
    let search_p = Paragraph::new(format!(" {}{}", state.search_query, cursor)).block(search_block);
    f.render_widget(search_p, search_area);

    // 2. Results List
    let mut lines = Vec::new();

    if let Some(msg) = &state.online_lookup_msg {
        lines.push(Line::from(vec![
            Span::styled(format!(" 🌐 {}", msg), Style::default().fg(state.theme.warning).add_modifier(Modifier::BOLD)),
        ]));
        lines.push(Line::from(""));
    }

    if state.search_results.is_empty() {
        lines.push(Line::from(""));
        if state.search_query.trim().is_empty() {
            lines.push(Line::from(vec![
                Span::styled("  Type any word in Portuguese (e.g. 'onibus', 'amigo') or English to search.", Style::default().fg(state.theme.muted)),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  No local match for '{}'.", state.search_query),
                    Style::default().fg(state.theme.muted),
                ),
            ]));
            lines.push(Line::from(vec![
                Span::styled(
                    "  ▶ Press Enter to perform an Online Translation & Oxford Dictionary Lookup!",
                    Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD),
                ),
            ]));
        }
    } else {
        for (i, word) in state.search_results.iter().enumerate() {
            let is_sel = i == state.search_index;
            let pointer = if is_sel { " ▶ " } else { "   " };

            let cefr_str = match word.cefr_level {
                1 => "A1",
                2 => "A2",
                3 => "B1",
                4 => "B2",
                5 => "C1",
                6 => "C2",
                _ => "Custom",
            };

            let level_color = match word.cefr_level {
                1 => Color::Rgb(0x50, 0xfa, 0x7b),
                2 => Color::Rgb(0xb7, 0xcf, 0x95),
                3 => Color::Rgb(0xf7, 0xba, 0x88),
                4 => Color::Rgb(0xff, 0xb5, 0x9f),
                5 => Color::Rgb(0xc1, 0x8e, 0x9b),
                6 => Color::Rgb(0xbd, 0x93, 0xf9),
                _ => Color::Rgb(0x9a, 0xae, 0xbb),
            };

            let name_style = if is_sel {
                Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(state.theme.fg)
            };

            lines.push(Line::from(vec![
                Span::styled(pointer, Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
                Span::styled(format!("[{:<4}] ", cefr_str), Style::default().fg(level_color)),
                Span::styled(format!("{:<18}", word.english), name_style),
                Span::styled(format!("{:<14}", word.phonetic), Style::default().fg(state.theme.accent_secondary)),
                Span::styled(format!("[{:<6}] ", word.pos), Style::default().fg(state.theme.muted)),
                Span::styled(format!("PT: {:<20} ", word.portuguese), Style::default().fg(state.theme.fg).add_modifier(Modifier::BOLD)),
                Span::styled(format!("— {}", word.definition), Style::default().fg(state.theme.muted)),
            ]));
        }
    }

    let results_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border))
        .title(Span::styled(
            format!(" Vocabulary Matches ({}) ", state.search_results.len()),
            Style::default().fg(state.theme.accent_secondary),
        ));

    let p = Paragraph::new(lines).block(results_block);
    f.render_widget(p, results_area);

    // 3. Footer
    let footer_text = "Type to search  •  ↑↓/jk Navigate  •  Enter Add to Deck / Online Lookup  •  o Oxford Browser  •  Esc Back";
    let footer_p = Paragraph::new(Span::styled(footer_text, Style::default().fg(state.theme.muted)))
        .alignment(Alignment::Center);
    f.render_widget(footer_p, footer_area);
}
