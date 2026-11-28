use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::ui::app_state::AppState;

pub fn render_content_select(f: &mut Frame, state: &AppState) {
    let size = f.area();

    let vert_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(18),
            Constraint::Length(14),
            Constraint::Min(2),
        ])
        .split(size);

    let horiz_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(16),
            Constraint::Percentage(68),
            Constraint::Percentage(16),
        ])
        .split(vert_chunks[1]);

    let box_area = horiz_chunks[1];

    let selected_count = state.content_options.iter().filter(|o| o.selected).count();
    let title_line = format!(" Select Content  —  {} item(s) selected ", selected_count);

    let mut lines = Vec::new();

    for (i, opt) in state.content_options.iter().enumerate() {
        let is_focused = i == state.content_index;
        let checkbox = if opt.selected { "[✓]" } else { "[ ]" };

        let level_color = match opt.level_or_deck_id {
            1 => Color::Rgb(0x50, 0xfa, 0x7b), // A1 Green
            2 => Color::Rgb(0xb7, 0xcf, 0x95), // A2 Soft Green
            3 => Color::Rgb(0xf7, 0xba, 0x88), // B1 Peach
            4 => Color::Rgb(0xff, 0xb5, 0x9f), // B2 Coral
            5 => Color::Rgb(0xc1, 0x8e, 0x9b), // C1 Rose
            6 => Color::Rgb(0xbd, 0x93, 0xf9), // C2 Purple
            _ => Color::Rgb(0x9a, 0xae, 0xbb), // Custom Deck Cyan/Blue
        };

        let pointer = if is_focused { " ▶ " } else { "   " };

        let row_spans = vec![
            Span::styled(pointer, Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{} ", checkbox),
                if opt.selected {
                    Style::default().fg(state.theme.success).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(state.theme.muted)
                },
            ),
            Span::styled(
                format!("{:<14} ", opt.title),
                Style::default().fg(level_color).add_modifier(if is_focused { Modifier::BOLD } else { Modifier::empty() }),
            ),
            Span::styled(
                format!("{:<16} ", opt.count_label),
                Style::default().fg(state.theme.fg),
            ),
            Span::styled(
                &opt.subtitle,
                Style::default().fg(level_color),
            ),
        ];

        if is_focused {
            lines.push(Line::from(row_spans));
        } else {
            lines.push(Line::from(row_spans));
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border_active))
        .title(Span::styled(title_line, Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));

    let p = Paragraph::new(lines).block(block);
    f.render_widget(p, box_area);

    let footer_lines = vec![
        Line::from(vec![
            Span::styled("↑↓/jk Navigate  •  Space Toggle  •  a Select all  •  n Deselect all  •  Enter Start  •  Esc Back", Style::default().fg(state.theme.muted)),
        ]).alignment(Alignment::Center),
    ];
    let footer_p = Paragraph::new(footer_lines);
    f.render_widget(footer_p, vert_chunks[2]);
}
