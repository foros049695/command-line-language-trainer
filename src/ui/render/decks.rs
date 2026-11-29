use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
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
            Constraint::Length(3), // Action bar or New Deck input
            Constraint::Length(2), // Footer
        ])
        .split(size);

    let main_width = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(8),
            Constraint::Percentage(84),
            Constraint::Percentage(8),
        ])
        .split(size)[1];

    let sub_area = Rect::new(main_width.x, chunks[1].y, main_width.width, chunks[1].height);
    let split_area = Rect::new(main_width.x, chunks[2].y, main_width.width, chunks[2].height);
    let input_area = Rect::new(main_width.x, chunks[3].y, main_width.width, chunks[3].height);
    let footer_area = Rect::new(main_width.x, chunks[4].y, main_width.width, chunks[4].height);

    // 1. Subtitle Header
    let sub_line = Line::from(vec![
        Span::styled("📁 Decks & Vocabulary Editor ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled("— browse decks, add new words, or edit vocabulary cards", Style::default().fg(state.theme.muted)),
    ]).alignment(Alignment::Center);
    f.render_widget(Paragraph::new(sub_line), sub_area);

    // 2. Left / Right Split
    let pan_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(36), Constraint::Percentage(64)])
        .split(split_area);

    // Left: Decks List
    let mut deck_lines = vec![
        Line::from(vec![
            Span::styled(" + ", Style::default().fg(state.theme.success).add_modifier(Modifier::BOLD)),
            Span::styled("Create New Deck... (n)", Style::default().fg(state.theme.fg)),
        ]),
    ];

    for (i, d) in state.decks.iter().enumerate() {
        let is_selected = i == state.deck_index;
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

    let deck_border_style = if !state.deck_pane_focused && !state.is_creating_deck {
        Style::default().fg(state.theme.border_active)
    } else {
        Style::default().fg(state.theme.border)
    };

    let deck_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(deck_border_style)
        .title(Span::styled(" Decks [Tab: Switch Pane] ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));
    f.render_widget(Paragraph::new(deck_lines).block(deck_block), pan_chunks[0]);

    // Right: Words in Deck (with smooth vertical scrolling window)
    let visible_word_rows = pan_chunks[1].height.saturating_sub(2) as usize;
    let total_words = state.deck_words.len();

    let start_idx = if total_words == 0 || visible_word_rows == 0 {
        0
    } else if state.deck_word_index >= visible_word_rows {
        state.deck_word_index.saturating_sub(visible_word_rows - 1)
    } else {
        0
    };
    let end_idx = (start_idx + visible_word_rows).min(total_words);

    let mut word_lines = Vec::new();
    if state.deck_words.is_empty() {
        word_lines.push(Line::from(vec![
            Span::styled("  (This deck is currently empty — press 'a' to add a word!)", Style::default().fg(state.theme.muted)),
        ]));
    } else {
        for i in start_idx..end_idx {
            let w = &state.deck_words[i];
            let is_sel = i == state.deck_word_index;
            let prefix = if is_sel { " ▶ " } else { "   " };

            let eng_style = if is_sel && state.deck_pane_focused {
                Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)
            } else if is_sel {
                Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(state.theme.accent)
            };

            word_lines.push(Line::from(vec![
                Span::styled(prefix, Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)),
                Span::styled(format!("{:<16}", w.english), eng_style),
                Span::styled(format!("{:<13}", w.phonetic), Style::default().fg(state.theme.accent_secondary)),
                Span::styled(format!("— {}", w.portuguese), Style::default().fg(state.theme.fg)),
            ]));
        }
    }

    let word_border_style = if state.deck_pane_focused {
        Style::default().fg(state.theme.border_active)
    } else {
        Style::default().fg(state.theme.border)
    };

    let words_title = if total_words > 0 {
        format!(" Words in Selected Deck ({}/{}) [e: Edit | a: Add | d: Delete] ", state.deck_word_index + 1, total_words)
    } else {
        " Words in Selected Deck [a: Add Word] ".to_string()
    };

    let word_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(word_border_style)
        .title(Span::styled(words_title, Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)));
    f.render_widget(Paragraph::new(word_lines).block(word_block), pan_chunks[1]);

    // 3. New Deck Input Box or Action Bar
    if state.is_creating_deck {
        let input_block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(state.theme.border_active))
            .title(Span::styled(" Create New Deck ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));

        let input_p = Paragraph::new(format!(" Name: {}█", state.new_deck_name)).block(input_block);
        f.render_widget(input_p, input_area);
    } else {
        let action_block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(state.theme.border));

        let action_spans = vec![
            Span::styled(" [a] ", Style::default().fg(state.theme.success).add_modifier(Modifier::BOLD)),
            Span::styled("Add Word   ", Style::default().fg(state.theme.fg)),
            Span::styled(" [e/Enter] ", Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)),
            Span::styled("Edit Selected Card   ", Style::default().fg(state.theme.fg)),
            Span::styled(" [d] ", Style::default().fg(state.theme.error).add_modifier(Modifier::BOLD)),
            Span::styled("Remove   ", Style::default().fg(state.theme.fg)),
            Span::styled(" [n] ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled("New Deck   ", Style::default().fg(state.theme.fg)),
            Span::styled(" [p] ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled("Pronounce Audio   ", Style::default().fg(state.theme.fg)),
            Span::styled(" [i] ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled("View Photo", Style::default().fg(state.theme.fg)),
        ];

        let action_p = Paragraph::new(Line::from(action_spans).alignment(Alignment::Center)).block(action_block);
        f.render_widget(action_p, input_area);
    }

    // 4. Footer
    let footer_text = if state.is_creating_deck {
        "Type deck name  •  Enter: Create Deck  •  Esc: Cancel"
    } else if state.deck_pane_focused {
        "↑↓/jk: Navigate Words  •  e/Enter: Edit Word  •  a: Add Word  •  d: Remove Word  •  Tab/h: Focus Decks  •  Esc: Menu"
    } else {
        "↑↓/jk: Navigate Decks  •  Enter/l: Focus Words  •  a: Add Word  •  n: New Deck  •  Tab: Switch Pane  •  Esc: Menu"
    };
    let footer_p = Paragraph::new(Span::styled(footer_text, Style::default().fg(state.theme.muted)))
        .alignment(Alignment::Center);
    f.render_widget(footer_p, footer_area);

    // 5. Vocabulary Card Editor Modal (Overlay Dialog)
    if let Some(editor) = &state.word_editor {
        let modal_w = 78.min(size.width.saturating_sub(4));
        let modal_h = 20.min(size.height.saturating_sub(2));
        let modal_x = (size.width.saturating_sub(modal_w)) / 2;
        let modal_y = (size.height.saturating_sub(modal_h)) / 2;
        let modal_area = Rect::new(modal_x, modal_y, modal_w, modal_h);

        f.render_widget(Clear, modal_area);

        let title = if editor.word_id.is_some() {
            format!(" ✏️ Edit Vocabulary Card: {} ", editor.english)
        } else {
            " ✨ Add New Vocabulary Card ".to_string()
        };

        let modal_block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(state.theme.border_active))
            .style(Style::default().bg(Color::Rgb(0x13, 0x11, 0x18)))
            .title(Span::styled(title, Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));

        let fields = [
            ("1. English Word", &editor.english, "Target word or phrase (e.g. apple, mountain biking)"),
            ("2. Portuguese Meaning", &editor.portuguese, "Translations/synonyms (e.g. maçã, ciclismo)"),
            ("3. Phonetic IPA", &editor.phonetic, "Pronunciation (e.g. /ˈæpl/ or leave blank for auto)"),
            ("4. Part of Speech", &editor.pos, "Grammatical role (e.g. noun, verb, adj)"),
            ("5. English Definition", &editor.definition, "Explanation of meaning in English"),
            ("6. Example Sentence", &editor.example, "Sentence showing usage (use {word} for target)"),
            ("7. CEFR Level (1-6)", &format!("{} (Level {})", match editor.cefr_level {
                1 => "A1 (Beginner)",
                2 => "A2 (Elementary)",
                3 => "B1 (Intermediate)",
                4 => "B2 (Upper-Intermediate)",
                5 => "C1 (Advanced)",
                _ => "C2 (Mastery)",
            }, editor.cefr_level), "Press 1 to 6 to set CEFR level"),
        ];

        let mut modal_lines = vec![Line::from("")];

        for (idx, (label, val, hint)) in fields.iter().enumerate() {
            let is_active = idx == editor.field_index;
            let cursor = if is_active { "█" } else { "" };

            let label_style = if is_active {
                Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(state.theme.muted)
            };

            let val_style = if is_active {
                Style::default().fg(state.theme.fg).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(state.theme.fg)
            };

            let bullet = if is_active { " ▶ " } else { "   " };

            modal_lines.push(Line::from(vec![
                Span::styled(bullet, Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)),
                Span::styled(format!("{:<24}: ", label), label_style),
                Span::styled(format!("{}{}", val, cursor), val_style),
            ]));

            if is_active {
                modal_lines.push(Line::from(vec![
                    Span::raw("                           "),
                    Span::styled(format!("↳ {}", hint), Style::default().fg(state.theme.accent_secondary)),
                ]));
            }
        }

        modal_lines.push(Line::from(""));
        modal_lines.push(Line::from(vec![
            Span::styled("────────────────────────────────────────────────────────────────────────", Style::default().fg(state.theme.border)),
        ]).alignment(Alignment::Center));

        modal_lines.push(Line::from(vec![
            Span::styled("Tab / ↓: Next  •  Shift+Tab / ↑: Prev  •  Enter / Ctrl+S: Save & Apply  •  Esc: Cancel", Style::default().fg(state.theme.accent)),
        ]).alignment(Alignment::Center));

        let modal_p = Paragraph::new(modal_lines).block(modal_block);
        f.render_widget(modal_p, modal_area);
    }
}
