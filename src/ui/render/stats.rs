use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::ui::app_state::AppState;

pub fn render_stats(f: &mut Frame, state: &AppState) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top spacing
            Constraint::Length(5), // Top KPIs (Streak, Retention, Total Reviews)
            Constraint::Length(8), // Level Progress & Weakest Words Split
            Constraint::Min(7),    // 7-day chart & 12-week heatmap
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

    let kpi_area = Rect::new(main_width.x, chunks[1].y, main_width.width, chunks[1].height);
    let mid_area = Rect::new(main_width.x, chunks[2].y, main_width.width, chunks[2].height);
    let heat_area = Rect::new(main_width.x, chunks[3].y, main_width.width, chunks[3].height);
    let footer_area = Rect::new(main_width.x, chunks[4].y, main_width.width, chunks[4].height);

    let stats = if let Some(s) = &state.stats {
        s
    } else {
        return;
    };

    // 1. Top KPIs
    let kpi_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(34),
        ])
        .split(kpi_area);

    // Streak Box
    let streak_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.warning))
        .title(" Daily Streak ");
    let streak_p = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(" 🔥 ", Style::default()),
            Span::styled(format!("{} Days", stats.streak_days), Style::default().fg(state.theme.warning).add_modifier(Modifier::BOLD)),
        ]).alignment(Alignment::Center),
    ]).block(streak_block);
    f.render_widget(streak_p, kpi_chunks[0]);

    // Retention Box
    let ret_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.success))
        .title(" Retention Rate ");
    let ret_p = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(format!("{:.1}%", stats.retention_rate), Style::default().fg(state.theme.success).add_modifier(Modifier::BOLD)),
            Span::styled(" (Grades ≥ 3)", Style::default().fg(state.theme.muted)),
        ]).alignment(Alignment::Center),
    ]).block(ret_block);
    f.render_widget(ret_p, kpi_chunks[1]);

    // Total Reviews Box
    let rev_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.accent))
        .title(" Total Reviews ");
    let rev_p = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(format!("{}", stats.total_reviews), Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(" cards tested", Style::default().fg(state.theme.muted)),
        ]).alignment(Alignment::Center),
    ]).block(rev_block);
    f.render_widget(rev_p, kpi_chunks[2]);

    // 2. Middle Row: CEFR Progress (Left) + Weakest Words (Right)
    let mid_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(mid_area);

    // CEFR Progress
    let mut cefr_lines = Vec::new();
    let level_names = ["A1", "A2", "B1", "B2", "C1", "C2"];
    for (idx, name) in level_names.iter().enumerate() {
        let lvl = (idx + 1) as u8;
        let (studied, total) = stats.level_counts.get(&lvl).cloned().unwrap_or((0, 0));
        let pct = if total > 0 { (studied as f64 / total as f64) * 100.0 } else { 0.0 };
        let filled = (pct / 10.0).round() as usize;
        let empty = 10usize.saturating_sub(filled);
        let bar = format!("{}{}", "█".repeat(filled), "░".repeat(empty));

        cefr_lines.push(Line::from(vec![
            Span::styled(format!(" CEFR {:<3} ", name), Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(format!("[{}] ", bar), Style::default().fg(state.theme.success)),
            Span::styled(format!("{:>2}/{} ({:.0}%)", studied, total, pct), Style::default().fg(state.theme.fg)),
        ]));
    }
    let cefr_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border))
        .title(" CEFR Level Mastery ");
    f.render_widget(Paragraph::new(cefr_lines).block(cefr_block), mid_chunks[0]);

    // Weakest Words
    let mut weak_lines = Vec::new();
    if stats.weakest_words.is_empty() {
        weak_lines.push(Line::from(vec![
            Span::styled("  No review lapses yet. Keep studying!", Style::default().fg(state.theme.muted)),
        ]));
    } else {
        for (en, pt, ef, lapses) in &stats.weakest_words {
            weak_lines.push(Line::from(vec![
                Span::styled(format!(" • {:<14}", en), Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
                Span::styled(format!("({:<12}) ", pt), Style::default().fg(state.theme.muted)),
                Span::styled(format!("EF: {:.2} ", ef), Style::default().fg(state.theme.warning)),
                Span::styled(format!("Lapses: {}", lapses), Style::default().fg(state.theme.error)),
            ]));
        }
    }
    let weak_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border))
        .title(" Words Needing Review (Lowest EF) ");
    f.render_widget(Paragraph::new(weak_lines).block(weak_block), mid_chunks[1]);

    // 3. Heatmap & Activity
    let mut heat_lines = vec![
        Line::from(vec![
            Span::styled(" 7-Day Activity: ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
        ]),
    ];

    let mut day_spans = vec![Span::raw("   ")];
    for (day, count) in &stats.last_7_days {
        day_spans.push(Span::styled(format!("{}: ", day), Style::default().fg(state.theme.muted)));
        day_spans.push(Span::styled(format!("{} revs  ", count), Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)));
    }
    heat_lines.push(Line::from(day_spans));
    heat_lines.push(Line::from(""));

    heat_lines.push(Line::from(vec![
        Span::styled(" 12-Week Heatmap: ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(" [ ■ 0  ■ 1-5  ■ 6-15  ■ 16+ ]", Style::default().fg(state.theme.muted)),
    ]));

    let mut map_spans = vec![Span::raw("   ")];
    for (_date, count) in &stats.heatmap_12_weeks {
        let (ch, color) = match count {
            0 => ("·", state.theme.border),
            1..=5 => ("■", Color::Rgb(0x45, 0x85, 0x88)),
            6..=15 => ("■", state.theme.accent),
            _ => ("■", state.theme.success),
        };
        map_spans.push(Span::styled(format!("{} ", ch), Style::default().fg(color)));
    }
    heat_lines.push(Line::from(map_spans));

    let heat_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border_active))
        .title(" Activity & Study Heatmap ");
    f.render_widget(Paragraph::new(heat_lines).block(heat_block), heat_area);

    // 4. Footer
    let footer_p = Paragraph::new(Span::styled("Esc Back to Menu  •  :q Quit", Style::default().fg(state.theme.muted)))
        .alignment(Alignment::Center);
    f.render_widget(footer_p, footer_area);
}
