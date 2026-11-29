use anyhow::Result;
use std::collections::HashSet;
use std::time::Instant;

use crate::config::Config;
use crate::db::{CardRow, Database, DeckRow, StatsSummary, WordRow};
use crate::srs::{AnswerEvaluation, CardDirection, ReviewGrade};
use crate::ui::theme::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    SelectMode,
    SelectContent,
    Review,
    Evaluation,
    Decks,
    Search,
    Stats,
    About,
}

#[derive(Debug, Clone)]
pub struct ContentOption {
    pub id: i64, // 1..=6 for CEFR, >= 100 for Decks
    pub is_cefr: bool,
    pub level_or_deck_id: i64,
    pub title: String,
    pub count_label: String,
    pub subtitle: String,
    pub selected: bool,
}

pub struct AppState {
    pub db: Database,
    pub config: Config,
    pub theme: Theme,
    pub current_screen: Screen,
    pub should_quit: bool,

    // Menu
    pub menu_index: usize,

    // Study Mode
    pub mode_index: usize,
    pub selected_mode: CardDirection,

    // Content Selection
    pub content_options: Vec<ContentOption>,
    pub content_index: usize,

    // Review Session
    pub study_cards: Vec<CardRow>,
    pub study_index: usize,
    pub user_answer: String,
    pub eval_result: Option<AnswerEvaluation>,
    pub selected_grade: u8,
    pub session_correct: usize,
    pub session_wrong: usize,

    // Decks View
    pub decks: Vec<DeckRow>,
    pub deck_index: usize,
    pub deck_words: Vec<WordRow>,
    pub deck_word_index: usize,
    pub is_creating_deck: bool,
    pub new_deck_name: String,

    // Search & Browse
    pub search_query: String,
    pub search_results: Vec<WordRow>,
    pub search_index: usize,
    pub is_searching: bool,
    pub online_lookup_msg: Option<String>,

    // Stats
    pub stats: Option<StatsSummary>,

    // Audio & Image Platform
    pub audio: crate::audio::AudioPlayer,
    pub images: crate::image::ImageManager,

    // High-Resolution Kitty Graphics Protocol
    pub pending_kitty_image: std::cell::RefCell<Option<crate::image::KittyImagePlacement>>,
    pub rendered_kitty_image: Option<(std::path::PathBuf, u16, u16, u16, u16)>,

    // Feedback Toast
    pub toast: Option<(String, Instant)>,
}

impl AppState {
    pub fn new(db: Database, config: Config) -> Self {
        let mut state = Self {
            db,
            config,
            theme: Theme::default(),
            current_screen: Screen::Menu,
            should_quit: false,
            audio: crate::audio::AudioPlayer::new(),
            images: crate::image::ImageManager::new(),
            pending_kitty_image: std::cell::RefCell::new(None),
            rendered_kitty_image: None,
            menu_index: 0,
            mode_index: 0,
            selected_mode: CardDirection::PtToEn,
            content_options: Vec::new(),
            content_index: 0,
            study_cards: Vec::new(),
            study_index: 0,
            user_answer: String::new(),
            eval_result: None,
            selected_grade: 4, // Default Good
            session_correct: 0,
            session_wrong: 0,
            decks: Vec::new(),
            deck_index: 0,
            deck_words: Vec::new(),
            deck_word_index: 0,
            is_creating_deck: false,
            new_deck_name: String::new(),
            search_query: String::new(),
            search_results: Vec::new(),
            search_index: 0,
            is_searching: true,
            online_lookup_msg: None,
            stats: None,
            toast: None,
        };

        state.refresh_content_options();
        state.refresh_decks();
        state.refresh_search();
        state
    }

    pub fn set_toast(&mut self, msg: &str) {
        self.toast = Some((msg.to_string(), Instant::now()));
    }

    pub fn refresh_decks(&mut self) {
        if let Ok(decks) = self.db.get_decks() {
            self.decks = decks;
            if self.deck_index >= self.decks.len() && !self.decks.is_empty() {
                self.deck_index = self.decks.len() - 1;
            }
            self.refresh_deck_words();
        }
    }

    pub fn refresh_deck_words(&mut self) {
        if let Some(deck) = self.decks.get(self.deck_index) {
            if let Ok(words) = self.db.get_deck_words(deck.id) {
                self.deck_words = words;
                if self.deck_word_index >= self.deck_words.len() && !self.deck_words.is_empty() {
                    self.deck_word_index = self.deck_words.len() - 1;
                }
            } else {
                self.deck_words.clear();
            }
        } else {
            self.deck_words.clear();
        }
    }

    pub fn refresh_search(&mut self) {
        if let Ok(results) = self.db.search_words(&self.search_query) {
            self.search_results = results;
            if self.search_index >= self.search_results.len() && !self.search_results.is_empty() {
                self.search_index = self.search_results.len() - 1;
            }
        }
    }

    pub fn refresh_content_options(&mut self) {
        let count_a1 = self.db.get_cefr_word_count(1).unwrap_or(927);
        let count_a2 = self.db.get_cefr_word_count(2).unwrap_or(760);
        let count_b1 = self.db.get_cefr_word_count(3).unwrap_or(720);
        let count_b2 = self.db.get_cefr_word_count(4).unwrap_or(1317);
        let count_c1 = self.db.get_cefr_word_count(5).unwrap_or(1294);
        let count_c2 = self.db.get_cefr_word_count(6).unwrap_or(910);

        let mut opts = vec![
            ContentOption {
                id: 1,
                is_cefr: true,
                level_or_deck_id: 1,
                title: "CEFR A1".to_string(),
                count_label: format!("{} words", count_a1),
                subtitle: "Beginner".to_string(),
                selected: true,
            },
            ContentOption {
                id: 2,
                is_cefr: true,
                level_or_deck_id: 2,
                title: "CEFR A2".to_string(),
                count_label: format!("{} words", count_a2),
                subtitle: "Elementary".to_string(),
                selected: true,
            },
            ContentOption {
                id: 3,
                is_cefr: true,
                level_or_deck_id: 3,
                title: "CEFR B1".to_string(),
                count_label: format!("{} words", count_b1),
                subtitle: "Intermediate".to_string(),
                selected: true,
            },
            ContentOption {
                id: 4,
                is_cefr: true,
                level_or_deck_id: 4,
                title: "CEFR B2".to_string(),
                count_label: format!("{} words", count_b2),
                subtitle: "Upper-Int.".to_string(),
                selected: true,
            },
            ContentOption {
                id: 5,
                is_cefr: true,
                level_or_deck_id: 5,
                title: "CEFR C1".to_string(),
                count_label: format!("{} words", count_c1),
                subtitle: "Advanced".to_string(),
                selected: false,
            },
            ContentOption {
                id: 6,
                is_cefr: true,
                level_or_deck_id: 6,
                title: "CEFR C2".to_string(),
                count_label: format!("{} words", count_c2),
                subtitle: "Mastery".to_string(),
                selected: false,
            },
        ];

        if let Ok(decks) = self.db.get_decks() {
            for d in decks {
                opts.push(ContentOption {
                    id: 100 + d.id,
                    is_cefr: false,
                    level_or_deck_id: d.id,
                    title: format!("📁 {}", d.name),
                    count_label: format!("{} words", d.word_count),
                    subtitle: "Custom Deck".to_string(),
                    selected: false,
                });
            }
        }

        self.content_options = opts;
    }

    pub fn start_study_session(&mut self) -> Result<bool> {
        let mut selected_levels = HashSet::new();
        let mut selected_decks = HashSet::new();

        for opt in &self.content_options {
            if opt.selected {
                if opt.is_cefr {
                    selected_levels.insert(opt.level_or_deck_id as u8);
                } else {
                    selected_decks.insert(opt.level_or_deck_id);
                }
            }
        }

        let cards = self.db.get_study_cards(
            self.selected_mode,
            &selected_levels,
            &selected_decks,
            self.config.session_size,
        )?;

        if cards.is_empty() {
            self.set_toast("No due cards found for selected content!");
            return Ok(false);
        }

        self.study_cards = cards;
        self.study_index = 0;
        self.user_answer.clear();
        self.eval_result = None;
        self.session_correct = 0;
        self.session_wrong = 0;
        self.current_screen = Screen::Review;

        if let Some(first_card) = self.study_cards.first() {
            self.audio.play_word(&first_card.word.english);
        }

        // Prefetch images for all session cards in the background
        let session_words: Vec<String> = self.study_cards.iter().map(|c| c.word.english.clone()).collect();
        self.images.prefetch_async(session_words);

        Ok(true)
    }

    pub fn submit_answer(&mut self) {
        if let Some(card) = self.study_cards.get(self.study_index) {
            let expected = match self.selected_mode {
                CardDirection::PtToEn | CardDirection::DefToEn | CardDirection::ClozeToEn => {
                    &card.word.english
                }
                CardDirection::EnToPt => &card.word.portuguese,
            };

            let eval = crate::srs::check_answer(&self.user_answer, expected, self.selected_mode);
            match &eval {
                AnswerEvaluation::Correct => {
                    self.session_correct += 1;
                    self.selected_grade = 4; // Good
                }
                AnswerEvaluation::Typo(_) => {
                    self.session_correct += 1;
                    self.selected_grade = 3; // Okay
                }
                AnswerEvaluation::Incorrect => {
                    self.session_wrong += 1;
                    self.selected_grade = 1; // Wrong
                }
            }
            self.eval_result = Some(eval);
            self.current_screen = Screen::Evaluation;
        }
    }

    pub fn confirm_grade(&mut self) {
        if let Some(card) = self.study_cards.get(self.study_index) {
            let grade = ReviewGrade::from_u8(self.selected_grade);
            let _ = self.db.record_review(card.id, grade);
        }

        self.study_index += 1;
        self.user_answer.clear();
        self.eval_result = None;

        if self.study_index >= self.study_cards.len() {
            self.audio.stop();
            self.set_toast("Session completed! Great work!");
            self.current_screen = Screen::Menu;
        } else {
            if let Some(next_card) = self.study_cards.get(self.study_index) {
                self.audio.play_word(&next_card.word.english);
                if !self.images.has_image(&next_card.word.english) {
                    self.images.prefetch_async(vec![next_card.word.english.clone()]);
                }
            }
            self.current_screen = Screen::Review;
        }
    }
}
