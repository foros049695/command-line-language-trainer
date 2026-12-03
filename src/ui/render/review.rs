use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

use crate::srs::{AnswerEvaluation, CardDirection, ReviewGrade};
use crate::ui::app_state::{AppState, Screen};

pub fn render_review(f: &mut Frame, state: &AppState) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // Top spacing
            Constraint::Length(2), // Progress & stats header
            Constraint::Length(3), // Mode box
            Constraint::Length(5), // Prompt box with CEFR badge
            Constraint::Length(3), // Answer input box
            Constraint::Min(8),    // Evaluation details, Audio & Image Platform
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

    let header_area = Rect::new(main_width.x, chunks[1].y, main_width.width, chunks[1].height);
    let mode_area = Rect::new(main_width.x, chunks[2].y, main_width.width, chunks[2].height);
    let prompt_area = Rect::new(main_width.x, chunks[3].y, main_width.width, chunks[3].height);
    let input_area = Rect::new(main_width.x, chunks[4].y, main_width.width, chunks[4].height);
    let eval_area = Rect::new(main_width.x, chunks[5].y, main_width.width, chunks[5].height);
    let footer_area = Rect::new(main_width.x, chunks[6].y, main_width.width, chunks[6].height);

    if state.study_cards.is_empty() {
        let p = Paragraph::new("No cards in study session!").alignment(Alignment::Center);
        f.render_widget(p, size);
        return;
    }

    let card = &state.study_cards[state.study_index];
    let total = state.study_cards.len();
    let current_num = state.study_index + 1;
    let progress_pct = ((state.study_index as f64 / total as f64) * 100.0).round() as u16;

    // 1. Progress Header
    let progress_line = Line::from(vec![
        Span::styled(format!("  {}%  ", progress_pct), Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
        Span::styled(format!("{}/{}  ", current_num, total), Style::default().fg(state.theme.fg).add_modifier(Modifier::BOLD)),
        Span::styled(format!("✓ {}  ", state.session_correct), Style::default().fg(state.theme.success).add_modifier(Modifier::BOLD)),
        Span::styled(format!("✗ {}", state.session_wrong), Style::default().fg(state.theme.error).add_modifier(Modifier::BOLD)),
    ]);
    let progress_p = Paragraph::new(progress_line).alignment(Alignment::Center);
    f.render_widget(progress_p, header_area);

    // 2. Mode Box
    let mode_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border_active))
        .title(Span::styled(" Mode ", Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)));
    let mode_p = Paragraph::new(card.direction.display_title())
        .alignment(Alignment::Center)
        .block(mode_block);
    f.render_widget(mode_p, mode_area);

    // 3. Prompt Box with Level Badge
    let cefr_badge = match card.word.cefr_level {
        1 => "CEFR A1",
        2 => "CEFR A2",
        3 => "CEFR B1",
        4 => "CEFR B2",
        5 => "CEFR C1",
        6 => "CEFR C2",
        _ => "Custom",
    };

    let prompt_text = match card.direction {
        CardDirection::PtToEn => &card.word.portuguese,
        CardDirection::EnToPt => &card.word.english,
        CardDirection::DefToEn => &card.word.definition,
        CardDirection::ClozeToEn => &card.word.example.replace("{word}", "_____"),
    };

    let prompt_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(state.theme.border))
        .title(Span::styled(
            format!(" {} ", card.direction.prompt_title()),
            Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD),
        ));

    let prompt_lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(
                format!("  {}  ", prompt_text),
                Style::default().fg(state.theme.fg).add_modifier(Modifier::BOLD),
            ),
        ]).alignment(Alignment::Center),
    ];

    let prompt_p = Paragraph::new(prompt_lines).block(prompt_block);
    f.render_widget(prompt_p, prompt_area);

    // Badge in top right corner of prompt box
    let badge_rect = Rect::new(
        prompt_area.x + prompt_area.width.saturating_sub(13),
        prompt_area.y,
        12,
        1,
    );
    let badge_p = Paragraph::new(Span::styled(
        format!("[ {} ]", cefr_badge),
        Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD),
    ));
    f.render_widget(badge_p, badge_rect);

    // 4. Answer Input Box
    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(if state.current_screen == Screen::Review {
            Style::default().fg(state.theme.border_active)
        } else {
            Style::default().fg(state.theme.border)
        })
        .title(Span::styled(" Your Answer ", Style::default().fg(state.theme.accent)));

    let cursor = if state.current_screen == Screen::Review { "█" } else { "" };
    let input_p = Paragraph::new(format!(" {}{}", state.user_answer, cursor)).block(input_block);
    f.render_widget(input_p, input_area);

    let has_image = state.images.has_image_for(&card.word.english, &card.word.pos);
    if !has_image && crate::image::ImageManager::is_visualizable(&card.word.english, &card.word.pos) {
        state.images.prefetch_async(vec![card.word.english.clone()]);
    }
    let is_kitty = crate::image::ImageManager::supports_kitty_graphics();
    let (audio_status_text, _audio_hint_text) = state.audio.status_text();

    // 5. Evaluation Details or Audio/Image Study Platform
    if state.current_screen == Screen::Evaluation {
        if let Some(eval) = &state.eval_result {
            let (status_text, status_color) = match eval {
                AnswerEvaluation::Correct => ("✓ Correct!", state.theme.success),
                AnswerEvaluation::Typo(_msg) => ("~ Almost Correct (Typo Tolerance)", state.theme.warning),
                AnswerEvaluation::Incorrect => ("✗ Incorrect", state.theme.error),
            };

            let avail_card_h = eval_area.height.saturating_sub(6);
            let (card_height, img_h, img_w) = if has_image {
                let ch = avail_card_h.min(28).max(18);
                let ih = ch.saturating_sub(10).min(18).max(8);
                let iw = eval_area.width.saturating_sub(12).min(68).max(30);
                (ch, ih, iw)
            } else {
                (8, 0, 0)
            };
            let eval_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(card_height), // National Geographic / Close-up Card layout
                    Constraint::Length(3),           // Media playback controls
                    Constraint::Length(3),           // SM-2 Recall Rating Bar
                ])
                .split(eval_area);

            // Close-up Card Block (Faithful to Image 4 reference)
            let card_block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(status_color))
                .title(Span::styled(format!(" {} ", status_text), Style::default().fg(status_color).add_modifier(Modifier::BOLD)));

            let mut card_lines = Vec::new();

            // 1. Example sentence at top with target word highlighted
            let ex_display = card.word.example.replace("{word}", &card.word.english);
            card_lines.push(Line::from(""));
            card_lines.push(Line::from(vec![
                Span::styled(format!("  {}  ", ex_display), Style::default().fg(state.theme.fg).add_modifier(Modifier::BOLD)),
            ]).alignment(Alignment::Center));

            // 2. Definition in cyan / accent
            card_lines.push(Line::from(vec![
                Span::styled(format!("  {}  ", card.word.definition), Style::default().fg(state.theme.accent_secondary)),
            ]).alignment(Alignment::Center));

            // 3. Inline high-resolution image preview
            if has_image {
                let img_path = state.images.get_image_path(&card.word.english);
                if is_kitty {
                    let col = eval_chunks[0].x + (eval_chunks[0].width.saturating_sub(img_w)) / 2 + 1;
                    let row = eval_chunks[0].y + 4;
                    state.pending_kitty_image.replace(Some(crate::image::KittyImagePlacement {
                        path: img_path,
                        col,
                        row,
                        cols: img_w,
                        rows: img_h,
                    }));
                    for _ in 0..img_h {
                        card_lines.push(Line::from(""));
                    }
                } else {
                    let img_lines = state.images.get_visual_lines(&card.word.english, card.word.cefr_level, img_w, img_h);
                    for il in img_lines {
                        card_lines.push(il.alignment(Alignment::Center));
                    }
                }
            }

            // 4. Target word highlighted in badge
            card_lines.push(Line::from(vec![
                Span::styled(
                    format!(" [ {} ] ", card.word.english),
                    Style::default().fg(state.theme.success).add_modifier(Modifier::BOLD),
                ),
            ]).alignment(Alignment::Center));

            // 5. Divider
            card_lines.push(Line::from(vec![
                Span::styled("────────────────────────────────────────────────", Style::default().fg(state.theme.border)),
            ]).alignment(Alignment::Center));

            // 6. Word details: English, Phonetic, POS, Portuguese translation
            let mut details_spans = vec![
                Span::styled(format!("{} ", card.word.english), Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            ];
            if !card.word.phonetic.is_empty() {
                details_spans.push(Span::styled(format!("{} ", card.word.phonetic), Style::default().fg(state.theme.accent_secondary)));
            }
            if !card.word.pos.is_empty() {
                details_spans.push(Span::styled(format!("({}) ", card.word.pos), Style::default().fg(state.theme.muted)));
            }
            details_spans.push(Span::styled(format!("— {}", card.word.portuguese), Style::default().fg(state.theme.fg).add_modifier(Modifier::BOLD)));

            card_lines.push(Line::from(details_spans).alignment(Alignment::Center));

            let card_p = Paragraph::new(card_lines).block(card_block);
            f.render_widget(card_p, eval_chunks[0]);

            // Media control bar
            let mut media_spans = vec![
                Span::styled(format!(" {} ", audio_status_text), Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
                Span::styled(format!("(p: Pausar | r: Repetir)   "), Style::default().fg(state.theme.muted)),
            ];
            if has_image {
                media_spans.push(Span::styled("│   [ 🖼 Imagem ] (i: Ver Foto em Alta Resolução)", Style::default().fg(state.theme.accent_secondary).add_modifier(Modifier::BOLD)));
            }

            let media_block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(state.theme.border))
                .title(Span::styled(" Áudio & Mídia ", Style::default().fg(state.theme.accent_secondary)));
            let media_p = Paragraph::new(Line::from(media_spans).alignment(Alignment::Center)).block(media_block);
            f.render_widget(media_p, eval_chunks[1]);

            // Rating Bar
            let grades = [
                ReviewGrade::Blackout,
                ReviewGrade::Wrong,
                ReviewGrade::Hard,
                ReviewGrade::Okay,
                ReviewGrade::Good,
                ReviewGrade::Perfect,
            ];

            let mut grade_spans = Vec::new();
            for g in grades {
                let grade_num = g as u8;
                let is_selected = grade_num == state.selected_grade;
                let label = g.label();

                if is_selected {
                    grade_spans.push(Span::styled(
                        format!(" {} ", label),
                        Style::default()
                            .bg(state.theme.selected_bg)
                            .fg(state.theme.selected_fg)
                            .add_modifier(Modifier::BOLD),
                    ));
                } else {
                    grade_spans.push(Span::styled(
                        format!(" {} ", label),
                        Style::default().fg(state.theme.fg),
                    ));
                }
                grade_spans.push(Span::raw("   "));
            }

            let rating_block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(state.theme.border_active))
                .title(Span::styled(" Rate your recall ", Style::default().fg(state.theme.accent)));

            let rating_p = Paragraph::new(Line::from(grade_spans).alignment(Alignment::Center)).block(rating_block);
            f.render_widget(rating_p, eval_chunks[2]);
        }
    } else {
        // Review Screen: Show inline image preview (if image exists) + Audio status
        let mut visual_widget_lines = Vec::new();

        if has_image {
            let img_path = state.images.get_image_path(&card.word.english);
            let img_h = eval_area.height.saturating_sub(6).min(18).max(8);
            let img_w = eval_area.width.saturating_sub(12).min(68).max(30);

            if is_kitty {
                let col = eval_area.x + (eval_area.width.saturating_sub(img_w)) / 2 + 1;
                let row = eval_area.y + 2;
                state.pending_kitty_image.replace(Some(crate::image::KittyImagePlacement {
                    path: img_path,
                    col,
                    row,
                    cols: img_w,
                    rows: img_h,
                }));
                for _ in 0..img_h {
                    visual_widget_lines.push(Line::from(""));
                }
            } else {
                let img_lines = state.images.get_visual_lines(&card.word.english, card.word.cefr_level, img_w, img_h);
                for line in img_lines {
                    visual_widget_lines.push(line.alignment(Alignment::Center));
                }
            }
            visual_widget_lines.push(Line::from(""));
        }

        let mut media_status_spans = vec![
            Span::styled(format!(" {} ", audio_status_text), Style::default().fg(state.theme.accent).add_modifier(Modifier::BOLD)),
            Span::styled(format!("(Ctrl+P: Pausar | Ctrl+R: Repetir)   "), Style::default().fg(state.theme.muted)),
        ];
        if has_image {
            media_status_spans.push(Span::styled("│   [ 🖼 Imagem Local ] (Ctrl+I / F4: Abrir Foto)", Style::default().fg(state.theme.accent_secondary)));
        }

        visual_widget_lines.push(Line::from(media_status_spans).alignment(Alignment::Center));
        visual_widget_lines.push(Line::from(vec![
            Span::styled("Digite a resposta e pressione Enter para validar", Style::default().fg(state.theme.muted)),
        ]).alignment(Alignment::Center));

        let visual_block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(state.theme.border))
            .title(Span::styled(" Áudio & Representação Visual ", Style::default().fg(state.theme.accent)));

        let visual_p = Paragraph::new(visual_widget_lines).block(visual_block);
        f.render_widget(visual_p, eval_area);
    }

    // 6. Footer Navigation
    let footer_spans = if state.current_screen == Screen::Review {
        vec![
            Span::styled("Enter: Enviar  •  Ctrl+P: Pausar Áudio  •  Ctrl+R: Repetir  •  Ctrl+I / F4: Ver Imagem  •  Esc: Menu", Style::default().fg(state.theme.muted)),
        ]
    } else {
        vec![
            Span::styled("←/h →/l: Nota  •  0-5: Selecionar  •  Enter: Confirmar  •  p: Pausar  •  r: Repetir  •  i: Ver Imagem  •  y: Copiar  •  Esc: Menu", Style::default().fg(state.theme.muted)),
        ]
    };
    let footer_p = Paragraph::new(Line::from(footer_spans).alignment(Alignment::Center));
    f.render_widget(footer_p, footer_area);
}
