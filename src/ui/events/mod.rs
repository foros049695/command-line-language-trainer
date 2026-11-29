use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::dict::{open_oxford_in_browser, query_online_word};
use crate::srs::CardDirection;
use crate::ui::app_state::{AppState, Screen};

pub fn handle_key_event(state: &mut AppState, key: KeyEvent) -> Result<()> {
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        state.should_quit = true;
        return Ok(());
    }

    match state.current_screen {
        Screen::Menu => handle_menu_keys(state, key),
        Screen::SelectMode => handle_select_mode_keys(state, key),
        Screen::SelectContent => handle_select_content_keys(state, key),
        Screen::Review => handle_review_keys(state, key),
        Screen::Evaluation => handle_eval_keys(state, key),
        Screen::Decks => handle_decks_keys(state, key),
        Screen::Search => handle_search_keys(state, key),
        Screen::Stats => handle_stats_keys(state, key),
        Screen::About => handle_about_keys(state, key),
    }
    Ok(())
}

fn handle_menu_keys(state: &mut AppState, key: KeyEvent) {
    match key.code {
        KeyCode::Down | KeyCode::Char('j') => {
            state.menu_index = (state.menu_index + 1) % 8;
        }
        KeyCode::Up | KeyCode::Char('k') => {
            state.menu_index = (state.menu_index + 7) % 8;
        }
        KeyCode::Char('q') => {
            state.should_quit = true;
        }
        KeyCode::Enter => match state.menu_index {
            0 => {
                state.current_screen = Screen::SelectMode;
            }
            1 => {
                if let Ok(stats) = state.db.get_stats() {
                    state.stats = Some(stats);
                    state.current_screen = Screen::Stats;
                }
            }
            2 => {
                state.refresh_decks();
                state.current_screen = Screen::Decks;
            }
            3 => {
                state.refresh_search();
                state.current_screen = Screen::Search;
            }
            4 => {
                state.current_screen = Screen::About;
            }
            5 => {
                let _ = state.db.clear_all_custom_words();
                state.refresh_search();
                state.refresh_decks();
                state.set_toast("Cleared all custom words!");
            }
            6 => {
                let _ = state.db.reset_all_progress();
                state.set_toast("All progress reset to day 1!");
            }
            7 => {
                state.should_quit = true;
            }
            _ => {}
        },
        _ => {}
    }
}

fn handle_select_mode_keys(state: &mut AppState, key: KeyEvent) {
    match key.code {
        KeyCode::Down | KeyCode::Char('j') => {
            state.mode_index = (state.mode_index + 1) % 4;
        }
        KeyCode::Up | KeyCode::Char('k') => {
            state.mode_index = (state.mode_index + 3) % 4;
        }
        KeyCode::Enter => {
            state.selected_mode = match state.mode_index {
                0 => CardDirection::PtToEn,
                1 => CardDirection::EnToPt,
                2 => CardDirection::DefToEn,
                3 => CardDirection::ClozeToEn,
                _ => CardDirection::PtToEn,
            };
            state.refresh_content_options();
            state.current_screen = Screen::SelectContent;
        }
        KeyCode::Esc | KeyCode::Char('q') => {
            state.current_screen = Screen::Menu;
        }
        _ => {}
    }
}

fn handle_select_content_keys(state: &mut AppState, key: KeyEvent) {
    match key.code {
        KeyCode::Down | KeyCode::Char('j') => {
            if !state.content_options.is_empty() {
                state.content_index = (state.content_index + 1) % state.content_options.len();
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            if !state.content_options.is_empty() {
                state.content_index = (state.content_index + state.content_options.len() - 1) % state.content_options.len();
            }
        }
        KeyCode::Char(' ') => {
            if let Some(opt) = state.content_options.get_mut(state.content_index) {
                opt.selected = !opt.selected;
            }
        }
        KeyCode::Char('a') => {
            for opt in &mut state.content_options {
                opt.selected = true;
            }
        }
        KeyCode::Char('n') => {
            for opt in &mut state.content_options {
                opt.selected = false;
            }
        }
        KeyCode::Enter => {
            let _ = state.start_study_session();
        }
        KeyCode::Esc => {
            state.current_screen = Screen::SelectMode;
        }
        _ => {}
    }
}

fn handle_review_keys(state: &mut AppState, key: KeyEvent) {
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('p') => {
                state.audio.toggle_pause();
                return;
            }
            KeyCode::Char('r') => {
                state.audio.replay();
                return;
            }
            KeyCode::Char('i') => {
                if let Some(card) = state.study_cards.get(state.study_index) {
                    state.images.open_image(&card.word.english);
                }
                return;
            }
            _ => {}
        }
    }

    match key.code {
        KeyCode::F(2) => {
            state.audio.toggle_pause();
        }
        KeyCode::F(3) => {
            state.audio.replay();
        }
        KeyCode::F(4) => {
            if let Some(card) = state.study_cards.get(state.study_index) {
                state.images.open_image(&card.word.english);
            }
        }
        KeyCode::Char(c) => {
            state.user_answer.push(c);
        }
        KeyCode::Backspace => {
            state.user_answer.pop();
        }
        KeyCode::Enter => {
            if !state.user_answer.trim().is_empty() {
                state.submit_answer();
            }
        }
        KeyCode::Esc => {
            state.audio.stop();
            state.current_screen = Screen::Menu;
        }
        _ => {}
    }
}

fn handle_eval_keys(state: &mut AppState, key: KeyEvent) {
    match key.code {
        KeyCode::Left | KeyCode::Char('h') => {
            state.selected_grade = state.selected_grade.saturating_sub(1);
        }
        KeyCode::Right | KeyCode::Char('l') => {
            state.selected_grade = (state.selected_grade + 1).min(5);
        }
        KeyCode::Char('p') | KeyCode::Char('P') | KeyCode::F(2) => {
            state.audio.toggle_pause();
        }
        KeyCode::Char('r') | KeyCode::Char('R') | KeyCode::F(3) => {
            state.audio.replay();
        }
        KeyCode::Char('i') | KeyCode::Char('I') | KeyCode::F(4) => {
            if let Some(card) = state.study_cards.get(state.study_index) {
                state.images.open_image(&card.word.english);
            }
        }
        KeyCode::Char(c @ '0'..='5') => {
            state.selected_grade = c.to_digit(10).unwrap_or(4) as u8;
        }
        KeyCode::Enter => {
            state.confirm_grade();
        }
        KeyCode::Esc => {
            state.audio.stop();
            state.current_screen = Screen::Menu;
        }
        KeyCode::Char('y') => {
            // Yank to clipboard
            if let Some(card) = state.study_cards.get(state.study_index) {
                if let Ok(mut clipboard) = arboard::Clipboard::new() {
                    let yank_text = format!("{} ({}) — {}", card.word.english, card.word.phonetic, card.word.portuguese);
                    if clipboard.set_text(yank_text).is_ok() {
                        state.set_toast("Copied word to clipboard!");
                    }
                }
            }
        }
        KeyCode::Char('o') | KeyCode::Char('O') => {
            // Open in Oxford Learner's Dictionary
            if let Some(card) = state.study_cards.get(state.study_index) {
                if open_oxford_in_browser(&card.word.english).is_ok() {
                    state.set_toast("Opened in Oxford Learner's Dictionary!");
                }
            }
        }
        _ => {}
    }
}

fn handle_decks_keys(state: &mut AppState, key: KeyEvent) {
    // 1. Vocabulary Card Editor Modal active
    if let Some(mut editor) = state.word_editor.take() {
        if (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('s'))
            || key.code == KeyCode::F(2)
        {
            state.word_editor = Some(editor);
            let _ = state.save_word_editor();
            return;
        }

        match key.code {
            KeyCode::Tab | KeyCode::Down => {
                editor.field_index = (editor.field_index + 1) % 7;
                state.word_editor = Some(editor);
            }
            KeyCode::BackTab | KeyCode::Up => {
                editor.field_index = (editor.field_index + 6) % 7;
                state.word_editor = Some(editor);
            }
            KeyCode::Char(c) => {
                match editor.field_index {
                    0 => editor.english.push(c),
                    1 => editor.portuguese.push(c),
                    2 => editor.phonetic.push(c),
                    3 => editor.pos.push(c),
                    4 => editor.definition.push(c),
                    5 => editor.example.push(c),
                    6 => {
                        if c >= '1' && c <= '6' {
                            editor.cefr_level = c.to_digit(10).unwrap() as u8;
                        }
                    }
                    _ => {}
                }
                state.word_editor = Some(editor);
            }
            KeyCode::Backspace => {
                match editor.field_index {
                    0 => { editor.english.pop(); }
                    1 => { editor.portuguese.pop(); }
                    2 => { editor.phonetic.pop(); }
                    3 => { editor.pos.pop(); }
                    4 => { editor.definition.pop(); }
                    5 => { editor.example.pop(); }
                    _ => {}
                }
                state.word_editor = Some(editor);
            }
            KeyCode::Enter => {
                if editor.field_index == 6 {
                    state.word_editor = Some(editor);
                    let _ = state.save_word_editor();
                } else {
                    editor.field_index += 1;
                    state.word_editor = Some(editor);
                }
            }
            KeyCode::Esc => {
                state.word_editor = None;
            }
            _ => {
                state.word_editor = Some(editor);
            }
        }
        return;
    }

    // 2. New Deck Name Input active
    if state.is_creating_deck {
        match key.code {
            KeyCode::Char(c) => {
                state.new_deck_name.push(c);
            }
            KeyCode::Backspace => {
                state.new_deck_name.pop();
            }
            KeyCode::Enter => {
                if !state.new_deck_name.trim().is_empty() {
                    let _ = state.db.create_deck(&state.new_deck_name);
                    state.new_deck_name.clear();
                    state.is_creating_deck = false;
                    state.refresh_decks();
                    state.set_toast("New deck created!");
                }
            }
            KeyCode::Esc => {
                state.is_creating_deck = false;
                state.new_deck_name.clear();
            }
            _ => {}
        }
        return;
    }

    // 3. Normal Decks Navigation
    match key.code {
        // Switch between Decks (Left) and Words (Right) panes
        KeyCode::Tab => {
            state.deck_pane_focused = !state.deck_pane_focused;
        }

        // Actions available in both panes
        KeyCode::Char('a') => {
            state.open_new_word_editor();
        }

        // Left Pane: Decks
        KeyCode::Down | KeyCode::Char('j') if !state.deck_pane_focused => {
            if !state.decks.is_empty() {
                state.deck_index = (state.deck_index + 1) % state.decks.len();
                state.deck_word_index = 0;
                state.refresh_deck_words();
            }
        }
        KeyCode::Up | KeyCode::Char('k') if !state.deck_pane_focused => {
            if !state.decks.is_empty() {
                state.deck_index = (state.deck_index + state.decks.len() - 1) % state.decks.len();
                state.deck_word_index = 0;
                state.refresh_deck_words();
            }
        }
        KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') if !state.deck_pane_focused => {
            if !state.deck_words.is_empty() {
                state.deck_pane_focused = true;
            }
        }
        KeyCode::Char('n') if !state.deck_pane_focused => {
            state.is_creating_deck = true;
            state.new_deck_name.clear();
        }

        // Right Pane: Words List
        KeyCode::Down | KeyCode::Char('j') if state.deck_pane_focused => {
            if !state.deck_words.is_empty() {
                state.deck_word_index = (state.deck_word_index + 1).min(state.deck_words.len().saturating_sub(1));
            }
        }
        KeyCode::Up | KeyCode::Char('k') if state.deck_pane_focused => {
            state.deck_word_index = state.deck_word_index.saturating_sub(1);
        }
        KeyCode::PageDown if state.deck_pane_focused => {
            if !state.deck_words.is_empty() {
                state.deck_word_index = (state.deck_word_index + 10).min(state.deck_words.len().saturating_sub(1));
            }
        }
        KeyCode::PageUp if state.deck_pane_focused => {
            state.deck_word_index = state.deck_word_index.saturating_sub(10);
        }
        KeyCode::Home if state.deck_pane_focused => {
            state.deck_word_index = 0;
        }
        KeyCode::End if state.deck_pane_focused => {
            if !state.deck_words.is_empty() {
                state.deck_word_index = state.deck_words.len().saturating_sub(1);
            }
        }
        KeyCode::Left | KeyCode::Char('h') if state.deck_pane_focused => {
            state.deck_pane_focused = false;
        }
        KeyCode::Char('e') | KeyCode::Enter if state.deck_pane_focused => {
            state.open_edit_word_editor();
        }
        KeyCode::Char('p') | KeyCode::Char(' ') if state.deck_pane_focused => {
            if let Some(word) = state.deck_words.get(state.deck_word_index) {
                state.audio.play_word(&word.english);
            }
        }
        KeyCode::Char('i') if state.deck_pane_focused => {
            if let Some(word) = state.deck_words.get(state.deck_word_index) {
                state.images.open_image(&word.english);
            }
        }
        KeyCode::Char('d') => {
            if !state.deck_words.is_empty() && state.deck_word_index < state.deck_words.len() {
                if let Some(deck) = state.decks.get(state.deck_index) {
                    let word = &state.deck_words[state.deck_word_index];
                    let _ = state.db.remove_word_from_deck(deck.id, word.id);
                    state.refresh_decks();
                    state.refresh_deck_words();
                    state.set_toast("Word removed from deck!");
                }
            }
        }

        KeyCode::Esc => {
            if state.deck_pane_focused {
                state.deck_pane_focused = false;
            } else {
                state.current_screen = Screen::Menu;
            }
        }
        _ => {}
    }
}

fn handle_search_keys(state: &mut AppState, key: KeyEvent) {
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('o') {
        if let Some(word) = state.search_results.get(state.search_index) {
            let _ = open_oxford_in_browser(&word.english);
            state.set_toast("Opened in Oxford Dictionary!");
        }
        return;
    }

    match key.code {
        KeyCode::Down => {
            if !state.search_results.is_empty() {
                state.search_index = (state.search_index + 1) % state.search_results.len();
            }
        }
        KeyCode::Up => {
            if !state.search_results.is_empty() {
                state.search_index = (state.search_index + state.search_results.len() - 1) % state.search_results.len();
            }
        }
        KeyCode::Char(c) => {
            state.search_query.push(c);
            state.online_lookup_msg = None;
            state.refresh_search();
        }
        KeyCode::Backspace => {
            state.search_query.pop();
            state.online_lookup_msg = None;
            state.refresh_search();
        }
        KeyCode::Enter => {
            if !state.search_results.is_empty() {
                // Add selected word to default deck (Favorites)
                if let Some(word) = state.search_results.get(state.search_index) {
                    if let Some(deck) = state.decks.first() {
                        let _ = state.db.add_word_to_deck(deck.id, word.id);
                        state.set_toast(&format!("Added '{}' to deck '{}'", word.english, deck.name));
                    }
                }
            } else if !state.search_query.trim().is_empty() {
                // Perform online translation & Oxford dictionary lookup
                state.online_lookup_msg = Some(format!("Looking up '{}' online...", state.search_query));
                if let Ok(res) = query_online_word(&state.search_query) {
                    if let Ok(word_id) = state.db.add_word(
                        &res.english,
                        &res.phonetic,
                        &res.pos,
                        &res.portuguese,
                        &res.definition,
                        &res.example,
                        1, // Custom / Beginner
                        true,
                    ) {
                        if let Some(deck) = state.decks.first() {
                            let _ = state.db.add_word_to_deck(deck.id, word_id);
                        }
                        state.online_lookup_msg = Some(format!("Added '{}' [{}] — {}", res.english, res.phonetic, res.portuguese));
                        state.refresh_search();
                        state.set_toast(&format!("Successfully learned '{}'!", res.english));
                    }
                } else {
                    state.online_lookup_msg = Some(format!("Could not reach dictionary service for '{}'", state.search_query));
                }
            }
        }
        KeyCode::Esc => {
            state.current_screen = Screen::Menu;
        }
        _ => {}
    }
}

fn handle_stats_keys(state: &mut AppState, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter => {
            state.current_screen = Screen::Menu;
        }
        _ => {}
    }
}

fn handle_about_keys(state: &mut AppState, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter => {
            state.current_screen = Screen::Menu;
        }
        _ => {}
    }
}
