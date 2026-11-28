use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::srs::CardDirection;
use crate::ui::app_state::AppState;

pub fn render_study_mode(f: &mut Frame, state: &AppState) {
    let size = f.area();

    let vert_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(22),
            Constraint::Length(12),
            Constraint::Min(2),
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

    let box_area = horiz_chunks[1];

    let modes = [
        (
            CardDirection::PtToEn,
            "Portuguese → English",
            "See Portuguese, write English",
        ),
        (
            CardDirection::EnToPt,
            "English → Portuguese",
            "See English, write meaning",
        ),
        (
            CardDirection::DefToEn,
            "Definition → English",
            "See Oxford definition, write English word",
        ),
        (
            CardDirection::ClozeToEn,
            "Example Cloze → English",
            "Fill in the blank in the example sentence",
        ),
    ];

    let mut lines = vec![
        Line::from(vec![
            Span::styled("Choose a study mode for this session:", Style::default().fg(state.theme.muted)),
        ]),
        Line::from(""),
    ];

    for (i, (_dir, title, desc)) in modes.iter().enumerate() {
        let is_focused = i == state.mode_index;
        let prefix = if is_focused { " ▶ ● " } else { "   ○ " };

        if is_focused {
            lines.push(Line::from(vec![
                Span::styled(prefix, Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!("{:<25} ", title),
                    Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("— {}", desc), Style::default().fg(state.theme.fg)),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled(prefix, Style::default().fg(state.theme.muted)),
                Span::styled(format!("{:<25} ", title), Style::default().fg(state.theme.fg)),
                Span::styled(format!("— {}", desc), Style::default().fg(state.theme.muted)),
            ]));
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border_active))
        .title(Span::styled(" Select Study Mode ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));

    let p = Paragraph::new(lines).block(block);
    f.render_widget(p, box_area);

    let footer_lines = vec![
        Line::from(vec![
            Span::styled("↑/k ↓/j Navigate  •  Enter Select  •  Esc Back to Menu", Style::default().fg(state.theme.muted)),
        ]).alignment(Alignment::Center),
    ];
    let footer_p = Paragraph::new(footer_lines);
    f.render_widget(footer_p, vert_chunks[2]);
}
