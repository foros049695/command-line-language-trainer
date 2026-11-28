use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

pub const MIN_EASE_FACTOR: f64 = 1.3;
pub const DEFAULT_EASE_FACTOR: f64 = 2.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewGrade {
    Blackout = 0,
    Wrong = 1,
    Hard = 2,
    Okay = 3,
    Good = 4,
    Perfect = 5,
}

impl ReviewGrade {
    pub fn from_u8(val: u8) -> Self {
        match val {
            0 => ReviewGrade::Blackout,
            1 => ReviewGrade::Wrong,
            2 => ReviewGrade::Hard,
            3 => ReviewGrade::Okay,
            4 => ReviewGrade::Good,
            5 => ReviewGrade::Perfect,
            _ => ReviewGrade::Okay,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ReviewGrade::Blackout => "[0] Blackout",
            ReviewGrade::Wrong => "[1] Wrong",
            ReviewGrade::Hard => "[2] Hard",
            ReviewGrade::Okay => "[3] Okay",
            ReviewGrade::Good => "[4] Good",
            ReviewGrade::Perfect => "[5] Perfect",
        }
    }

    pub fn color_hex(&self) -> &'static str {
        match self {
            ReviewGrade::Blackout => "#ff5555",
            ReviewGrade::Wrong => "#ffb4ab",
            ReviewGrade::Hard => "#f7ba88",
            ReviewGrade::Okay => "#d5c961",
            ReviewGrade::Good => "#b7cf95",
            ReviewGrade::Perfect => "#50fa7b",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardDirection {
    PtToEn,
    EnToPt,
    DefToEn,
    ClozeToEn,
}

impl CardDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            CardDirection::PtToEn => "pt_to_en",
            CardDirection::EnToPt => "en_to_pt",
            CardDirection::DefToEn => "def_to_en",
            CardDirection::ClozeToEn => "cloze_to_en",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "en_to_pt" => CardDirection::EnToPt,
            "def_to_en" => CardDirection::DefToEn,
            "cloze_to_en" => CardDirection::ClozeToEn,
            _ => CardDirection::PtToEn,
        }
    }

    pub fn display_title(&self) -> &'static str {
        match self {
            CardDirection::PtToEn => "Portuguese → English",
            CardDirection::EnToPt => "English → Portuguese",
            CardDirection::DefToEn => "Definition → English",
            CardDirection::ClozeToEn => "Example Cloze → English",
        }
    }

    pub fn prompt_title(&self) -> &'static str {
        match self {
            CardDirection::PtToEn => "Write the English word",
            CardDirection::EnToPt => "Write the Portuguese meaning",
            CardDirection::DefToEn => "Write the English word matching definition",
            CardDirection::ClozeToEn => "Fill in the blank with the English word",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SrsItem {
    pub reps: u32,
    pub interval_days: f64,
    pub ease_factor: f64,
    pub due_date: DateTime<Utc>,
    pub lapses: u32,
}

impl Default for SrsItem {
    fn default() -> Self {
        Self {
            reps: 0,
            interval_days: 0.0,
            ease_factor: DEFAULT_EASE_FACTOR,
            due_date: Utc::now(),
            lapses: 0,
        }
    }
}

pub fn update_sm2(item: &mut SrsItem, grade: ReviewGrade) {
    let q = grade as u8 as f64;
    let now = Utc::now();

    // Update Ease Factor (EF)
    let ef_delta = 0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02);
    item.ease_factor = (item.ease_factor + ef_delta).max(MIN_EASE_FACTOR);

    if (grade as u8) < 3 {
        // Failed review
        item.reps = 0;
        item.lapses += 1;
        item.interval_days = 0.1; // ~2.4 hours for review
        item.due_date = now + Duration::minutes(15);
    } else {
        // Successful review
        match item.reps {
            0 => item.interval_days = 1.0,
            1 => item.interval_days = 6.0,
            _ => item.interval_days = (item.interval_days * item.ease_factor).round().max(1.0),
        }
        item.reps += 1;
        let days_to_add = item.interval_days.max(1.0) as i64;
        item.due_date = now + Duration::days(days_to_add);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerEvaluation {
    Correct,
    Typo(String),
    Incorrect,
}

pub fn normalize_string(input: &str) -> String {
    input
        .trim()
        .to_lowercase()
        .replace(['.', ',', ';', '!', '?', '-', '_', '(', ')', '"', '\''], "")
        .replace('á', "a")
        .replace('à', "a")
        .replace('ã', "a")
        .replace('â', "a")
        .replace('é', "e")
        .replace('ê', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ô', "o")
        .replace('õ', "o")
        .replace('ú', "u")
        .replace('ç', "c")
}

pub fn check_answer(user_input: &str, expected: &str, _direction: CardDirection) -> AnswerEvaluation {
    let user_norm = normalize_string(user_input);
    if user_norm.is_empty() {
        return AnswerEvaluation::Incorrect;
    }

    // Split multiple expected answers if any (e.g. "onibus; autocarro", "to go / walk")
    let valid_options: Vec<String> = expected
        .split([';', '/', ','])
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(normalize_string)
        .collect();

    for opt in &valid_options {
        if user_norm == *opt {
            return AnswerEvaluation::Correct;
        }

        // Check typo tolerance using Levenshtein distance
        let dist = strsim::levenshtein(&user_norm, opt);
        let max_allowed_typo = if opt.len() <= 3 {
            0
        } else if opt.len() <= 6 {
            1
        } else {
            2
        };

        if dist <= max_allowed_typo {
            return AnswerEvaluation::Typo(format!("Close match: '{}'", opt));
        }
    }

    AnswerEvaluation::Incorrect
}
