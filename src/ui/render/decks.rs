use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::ui::app_state::AppState;

pub fn render_decks(f: &mut Frame, state: &AppState) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top spacing
            Constraint::Length(2), // Subtitle
            Constraint::Min(12),   // Split panes (Decks / Words)
            Constraint::Length(3), // New Deck input or prompt
            Constraint::Length(2), // Footer
        ])
        .split(size);

    let main_width = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(12),
            Constraint::Percentage(76),
            Constraint::Percentage(12),
        ])
        .split(size)[1];

    let sub_area = Rect::new(main_width.x, chunks[1].y, main_width.width, chunks[1].height);
    let split_area = Rect::new(main_width.x, chunks[2].y, main_width.width, chunks[2].height);
    let input_area = Rect::new(main_width.x, chunks[3].y, main_width.width, chunks[3].height);
    let footer_area = Rect::new(main_width.x, chunks[4].y, main_width.width, chunks[4].height);

    // 1. Subtitle Header
    let sub_line = Line::from(vec![
        Span::styled("📁 Decks ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled("— select a deck to review words, or create a new custom deck", Style::default().fg(state.theme.muted)),
    ]).alignment(Alignment::Center);
    f.render_widget(Paragraph::new(sub_line), sub_area);

    // 2. Left / Right Split
    let pan_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(38), Constraint::Percentage(62)])
        .split(split_area);

    // Left: Decks List
    let mut deck_lines = vec![
        Line::from(vec![
            Span::styled(" + ", Style::default().fg(state.theme.success).add_modifier(Modifier::BOLD)),
            Span::styled("Create New Deck...", Style::default().fg(state.theme.fg)),
        ]),
    ];

    for (i, d) in state.decks.iter().enumerate() {
        let is_selected = i == state.deck_index && !state.is_creating_deck;
        let prefix = if is_selected { " ▶ " } else { "   " };

        let style = if is_selected {
            Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(state.theme.fg)
        };

        deck_lines.push(Line::from(vec![
            Span::styled(prefix, Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled("📁 ", Style::default()),
            Span::styled(format!("{:<18}", d.name), style),
            Span::styled(format!("({} words)", d.word_count), Style::default().fg(state.theme.muted)),
        ]));
    }

    let deck_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(if !state.is_creating_deck {
            Style::default().fg(state.theme.border_active)
        } else {
            Style::default().fg(state.theme.border)
        })
        .title(Span::styled(" Decks ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));
    f.render_widget(Paragraph::new(deck_lines).block(deck_block), pan_chunks[0]);

    // Right: Words in Deck
    let mut word_lines = Vec::new();
    if state.deck_words.is_empty() {
        word_lines.push(Line::from(vec![
            Span::styled("  (This deck is currently empty)", Style::default().fg(state.theme.muted)),
        ]));
    } else {
        for (i, w) in state.deck_words.iter().enumerate() {
            let is_sel = i == state.deck_word_index;
            let prefix = if is_sel { " ▶ " } else { "   " };

            word_lines.push(Line::from(vec![
                Span::styled(prefix, Style::default().fg(state.theme.accent_secondary)),
                Span::styled(format!("{:<15}", w.english), Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
                Span::styled(format!("{:<12}", w.phonetic), Style::default().fg(state.theme.accent_secondary)),
                Span::styled(format!("— {}", w.portuguese), Style::default().fg(state.theme.fg)),
            ]));
        }
    }

    let word_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border))
        .title(Span::styled(" Words in Selected Deck ", Style::default().fg(state.theme.accent_secondary)));
    f.render_widget(Paragraph::new(word_lines).block(word_block), pan_chunks[1]);

    // 3. New Deck Input Box
    if state.is_creating_deck {
        let input_block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(state.theme.border_active))
            .title(Span::styled(" New Deck Name ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));

        let input_p = Paragraph::new(format!(" {}█", state.new_deck_name)).block(input_block);
        f.render_widget(input_p, input_area);
    } else {
        let hint_block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(state.theme.border));
        let hint_p = Paragraph::new(" Press 'n' to create a new deck  •  'd' to remove word from deck").block(hint_block);
        f.render_widget(hint_p, input_area);
    }

    // 4. Footer
    let footer_text = if state.is_creating_deck {
        "Type deck name  •  Enter Create & Select  •  Esc Cancel"
    } else {
        "↑↓/jk Navigate  •  Enter Select Deck  •  n New Deck  •  Esc Menu"
    };
    let footer_p = Paragraph::new(Span::styled(footer_text, Style::default().fg(state.theme.muted)))
        .alignment(Alignment::Center);
    f.render_widget(footer_p, footer_area);
}
