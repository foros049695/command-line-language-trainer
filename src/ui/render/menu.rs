use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::ui::app_state::AppState;

pub fn render_menu(f: &mut Frame, state: &AppState) {
    let size = f.area();

    // Centered block
    let vert_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(15),
            Constraint::Length(7),  // Logo / Title
            Constraint::Length(14), // Menu Box
            Constraint::Min(2),    // Footer
        ])
        .split(size);

    let horiz_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(18),
            Constraint::Percentage(64),
            Constraint::Percentage(18),
        ])
        .split(vert_chunks[1]);

    let title_area = horiz_chunks[1];

    let menu_horiz = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(18),
            Constraint::Percentage(64),
            Constraint::Percentage(18),
        ])
        .split(vert_chunks[2]);

    let menu_area = menu_horiz[1];

    // 1. Draw Title & ASCII Art
    let title_lines = vec![
        Line::from(vec![
            Span::styled("   ██████╗ ██╗  ████████╗ ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  ██╔════╝ ██║  ╚══██╔══╝ ", Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  ╚██████╗ ███████╗██║    ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Command Line Language Trainer!", Style::default().fg(state.theme.fg).add_modifier(Modifier::BOLD)),
            Span::styled("  [CEFR A1–C2 • SM-2 Spaced Repetition]", Style::default().fg(state.theme.muted)),
        ]),
    ];

    let title_p = Paragraph::new(title_lines).alignment(Alignment::Center);
    f.render_widget(title_p, title_area);

    // 2. Draw Menu Options (matching screenshot 1)
    let menu_items = [
        ("📚", "Study / Review Cards", "Start an SM-2 spaced repetition session"),
        ("📊", "Stats & Report Card", "View streaks, retention rate, and activity heatmap"),
        ("➕", "Add Word to Deck", "Manage custom vocabulary decks"),
        ("🔍", "Search & Browse", "Look up words in PT/EN & Oxford Dictionary"),
        ("📖", "About / Rules / Algo", "How the SM-2 algorithm & CEFR scale work"),
        ("🗑️", "Clear Custom Words", "Delete all user-added custom vocabulary"),
        ("⚠️", "Reset All Progress", "Reset spaced repetition intervals to day 1"),
        ("❌", "Quit", "Exit the trainer (:q)"),
    ];

    let mut list_lines = Vec::new();
    for (i, (icon, title, _desc)) in menu_items.iter().enumerate() {
        if i == state.menu_index {
            list_lines.push(Line::from(vec![
                Span::styled(" ▶ ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
                Span::styled(format!("{} ", icon), Style::default()),
                Span::styled(
                    format!("{:<26}", title),
                    Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD),
                ),
            ]));
        } else {
            list_lines.push(Line::from(vec![
                Span::raw("   "),
                Span::styled(format!("{} ", icon), Style::default()),
                Span::styled(format!("{:<26}", title), Style::default().fg(state.theme.fg)),
            ]));
        }
    }

    let menu_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border_active))
        .title(Span::styled(" Menu ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));

    let menu_p = Paragraph::new(list_lines).block(menu_block);
    f.render_widget(menu_p, menu_area);

    // 3. Footer Navigation Hints
    let footer_area = vert_chunks[3];
    let footer_text = vec![
        Line::from(vec![
            Span::styled("↑/k ↓/j Navigate  •  Enter Select  •  :q Quit", Style::default().fg(state.theme.muted)),
        ]).alignment(Alignment::Center),
    ];
    let footer_p = Paragraph::new(footer_text);
    f.render_widget(footer_p, footer_area);
}
