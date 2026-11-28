use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::ui::app_state::AppState;

pub fn render_about(f: &mut Frame, state: &AppState) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top spacing
            Constraint::Min(16),   // About content
            Constraint::Length(2), // Footer
        ])
        .split(size);

    let main_width = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(14),
            Constraint::Percentage(72),
            Constraint::Percentage(14),
        ])
        .split(size)[1];

    let about_area = Rect::new(main_width.x, chunks[1].y, main_width.width, chunks[1].height);
    let footer_area = Rect::new(main_width.x, chunks[2].y, main_width.width, chunks[2].height);

    let text = vec![
        Line::from(vec![
            Span::styled("Command Line Language Trainer", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" (v0.1.0)", Style::default().fg(state.theme.muted)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("1. Spaced Repetition (SuperMemo SM-2 Algorithm):", Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("   • Grade 0 (Blackout): Total lapse. Interval resets to 1 day.", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • Grade 1 (Wrong): Incorrect, but familiar upon seeing the answer.", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • Grade 2 (Hard): Correct with tremendous effort or minor typo.", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • Grade 3 (Okay): Correct with reasonable hesitation.", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • Grade 4 (Good): Confident, fast recall. Interval multiplies by Ease Factor.", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • Grade 5 (Perfect): Instant, effortless recall.", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("2. CEFR Vocabulary Levels & Oxford 3000/5000:", Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("   • A1 / A2: Beginner to Elementary core vocabulary (~1,000 to ~2,000 words).", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • B1 / B2: Intermediate to Upper-Intermediate communication (~3,000 to ~5,000 words).", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • C1 / C2: Advanced to Mastery academic & professional fluency (~8,000 to ~16,000 words).", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("3. Portuguese-English Dual Direction & Oxford Lookups:", Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("   • Search in Portuguese (e.g. 'ônibus') to immediately find and study 'bus'.", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • Press 'i' or 'o' to open the official Oxford Learner's Dictionary in your browser.", Style::default().fg(state.theme.fg)),
        ]),
        Line::from(vec![
            Span::styled("   • Press 'y' to copy (yank) the current word or definition to your clipboard.", Style::default().fg(state.theme.fg)),
        ]),
    ];

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border_active))
        .title(Span::styled(" About / Rules / Algorithm ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));

    let p = Paragraph::new(text).block(block);
    f.render_widget(p, about_area);

    let footer_p = Paragraph::new(Span::styled("Esc Back to Menu  •  :q Quit", Style::default().fg(state.theme.muted)))
        .alignment(Alignment::Center);
    f.render_widget(footer_p, footer_area);
}
