use anyhow::Result;
use chrono::{DateTime, Duration, Local, NaiveDate, Utc};
use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::data::get_embedded_words;
use crate::srs::{normalize_string, CardDirection, ReviewGrade, SrsItem, update_sm2};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordRow {
    pub id: i64,
    pub english: String,
    pub phonetic: String,
    pub pos: String,
    pub portuguese: String,
    pub definition: String,
    pub example: String,
    pub cefr_level: u8,
    pub is_custom: bool,
}

#[derive(Debug, Clone)]
pub struct CardRow {
    pub id: i64,
    pub word_id: i64,
    pub direction: CardDirection,
    pub reps: u32,
    pub interval_days: f64,
    pub ease_factor: f64,
    pub due_date: DateTime<Utc>,
    pub lapses: u32,
    pub suspended: bool,
    pub word: WordRow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckRow {
    pub id: i64,
    pub name: String,
    pub word_count: usize,
}

#[derive(Debug, Clone)]
pub struct StatsSummary {
    pub streak_days: u32,
    pub total_reviews: u64,
    pub retention_rate: f64,
    pub level_counts: HashMap<u8, (usize, usize)>, // level -> (studied, total)
    pub weakest_words: Vec<(String, String, f64, u32)>, // (english, pt, ease_factor, lapses)
    pub last_7_days: Vec<(String, u64)>, // (day_label, count)
    pub heatmap_12_weeks: Vec<(NaiveDate, u64)>, // (date, count)
}

pub struct Database {
    pub conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let uri = format!("file:{}?nolock=1", path.display());
        let conn = Connection::open_with_flags(
            uri,
            OpenFlags::SQLITE_OPEN_URI
                | OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE,
        )?;
        let db = Database { conn };
        db.migrate()?;
        db.seed_if_empty()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode=DELETE;
            PRAGMA foreign_keys=ON;

            CREATE TABLE IF NOT EXISTS words (
                id                      INTEGER PRIMARY KEY AUTOINCREMENT,
                english                 TEXT NOT NULL UNIQUE,
                phonetic                TEXT NOT NULL,
                pos                     TEXT NOT NULL,
                portuguese              TEXT NOT NULL,
                portuguese_normalized   TEXT NOT NULL,
                definition              TEXT NOT NULL,
                example                 TEXT NOT NULL,
                cefr_level              INTEGER NOT NULL,
                is_custom               BOOLEAN NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS decks (
                id                      INTEGER PRIMARY KEY AUTOINCREMENT,
                name                    TEXT NOT NULL UNIQUE,
                created_at              TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS deck_words (
                deck_id                 INTEGER NOT NULL,
                word_id                 INTEGER NOT NULL,
                PRIMARY KEY (deck_id, word_id),
                FOREIGN KEY (deck_id) REFERENCES decks(id) ON DELETE CASCADE,
                FOREIGN KEY (word_id) REFERENCES words(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS cards (
                id                      INTEGER PRIMARY KEY AUTOINCREMENT,
                word_id                 INTEGER NOT NULL,
                direction               TEXT NOT NULL,
                reps                    INTEGER NOT NULL DEFAULT 0,
                interval_days           REAL NOT NULL DEFAULT 0.0,
                ease_factor             REAL NOT NULL DEFAULT 2.5,
                due_date                TEXT NOT NULL,
                last_reviewed           TEXT,
                lapses                  INTEGER NOT NULL DEFAULT 0,
                suspended               BOOLEAN NOT NULL DEFAULT 0,
                UNIQUE (word_id, direction),
                FOREIGN KEY (word_id) REFERENCES words(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS review_logs (
                id                      INTEGER PRIMARY KEY AUTOINCREMENT,
                card_id                 INTEGER NOT NULL,
                grade                   INTEGER NOT NULL,
                reviewed_at             TEXT NOT NULL,
                duration_ms             INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (card_id) REFERENCES cards(id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_words_pt_norm ON words(portuguese_normalized);
            CREATE INDEX IF NOT EXISTS idx_cards_due ON cards(due_date, suspended);
            "
        )?;
        Ok(())
    }

    fn seed_if_empty(&self) -> Result<()> {
        let count: i64 = self.conn.query_row("SELECT count(*) FROM words", [], |r| r.get(0))?;
        if count == 0 {
            let embedded = get_embedded_words();
            for rw in embedded {
                let norm = normalize_string(rw.portuguese);
                self.conn.execute(
                    "INSERT OR IGNORE INTO words (english, phonetic, pos, portuguese, portuguese_normalized, definition, example, cefr_level, is_custom)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0)",
                    params![rw.english, rw.phonetic, rw.pos, rw.portuguese, norm, rw.definition, rw.example, rw.cefr_level],
                )?;
            }

            // Create default card directions for all words
            self.ensure_cards_exist()?;

            // Create sample default deck
            self.create_deck("Favorites")?;
            self.create_deck("Travel")?;
        }
        Ok(())
    }

    pub fn ensure_cards_exist(&self) -> Result<()> {
        let directions = ["pt_to_en", "en_to_pt", "def_to_en", "cloze_to_en"];
        let now_str = Utc::now().to_rfc3339();

        let mut stmt = self.conn.prepare("SELECT id FROM words")?;
        let word_ids: Vec<i64> = stmt
            .query_map([], |r| r.get(0))?
            .filter_map(|r| r.ok())
            .collect();

        for wid in word_ids {
            for dir in &directions {
                self.conn.execute(
                    "INSERT OR IGNORE INTO cards (word_id, direction, reps, interval_days, ease_factor, due_date, lapses, suspended)
                     VALUES (?1, ?2, 0, 0.0, 2.5, ?3, 0, 0)",
                    params![wid, dir, now_str],
                )?;
            }
        }
        Ok(())
    }

    pub fn get_study_cards(
        &self,
        direction: CardDirection,
        selected_levels: &HashSet<u8>,
        selected_deck_ids: &HashSet<i64>,
        limit: usize,
    ) -> Result<Vec<CardRow>> {
        let dir_str = direction.as_str();

        let mut query = String::from(
            "SELECT c.id, c.word_id, c.direction, c.reps, c.interval_days, c.ease_factor, c.due_date, c.lapses, c.suspended,
                    w.id, w.english, w.phonetic, w.pos, w.portuguese, w.definition, w.example, w.cefr_level, w.is_custom
             FROM cards c
             JOIN words w ON c.word_id = w.id
             LEFT JOIN deck_words dw ON dw.word_id = w.id
             WHERE c.direction = ?1 AND c.suspended = 0 AND (
            ",
        );

        let mut conditions = Vec::new();
        if !selected_levels.is_empty() {
            let levels_str = selected_levels.iter().map(|l| l.to_string()).collect::<Vec<_>>().join(",");
            conditions.push(format!("w.cefr_level IN ({})", levels_str));
        }

        if !selected_deck_ids.is_empty() {
            let decks_str = selected_deck_ids.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(",");
            conditions.push(format!("dw.deck_id IN ({})", decks_str));
        }

        if conditions.is_empty() {
            return Ok(Vec::new());
        }

        query.push_str(&conditions.join(" OR "));
        query.push_str(
            ")
             GROUP BY c.id
             ORDER BY c.due_date ASC, c.reps ASC
             LIMIT ?2
            ",
        );

        let mut stmt = self.conn.prepare(&query)?;
        let card_iter = stmt.query_map(params![dir_str, limit as i64], |row| {
            let due_str: String = row.get(6)?;
            let due_date = DateTime::parse_from_rfc3339(&due_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());

            Ok(CardRow {
                id: row.get(0)?,
                word_id: row.get(1)?,
                direction: CardDirection::from_str(&row.get::<_, String>(2)?),
                reps: row.get(3)?,
                interval_days: row.get(4)?,
                ease_factor: row.get(5)?,
                due_date,
                lapses: row.get(7)?,
                suspended: row.get(8)?,
                word: WordRow {
                    id: row.get(9)?,
                    english: row.get(10)?,
                    phonetic: row.get(11)?,
                    pos: row.get(12)?,
                    portuguese: row.get(13)?,
                    definition: row.get(14)?,
                    example: row.get(15)?,
                    cefr_level: row.get(16)?,
                    is_custom: row.get(17)?,
                },
            })
        })?;

        let mut list = Vec::new();
        for c in card_iter {
            if let Ok(card) = c {
                list.push(card);
            }
        }
        Ok(list)
    }

    pub fn record_review(&self, card_id: i64, grade: ReviewGrade) -> Result<()> {
        let (reps, interval, ef, lapses): (u32, f64, f64, u32) = self.conn.query_row(
            "SELECT reps, interval_days, ease_factor, lapses FROM cards WHERE id = ?1",
            params![card_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;

        let mut item = SrsItem {
            reps,
            interval_days: interval,
            ease_factor: ef,
            due_date: Utc::now(),
            lapses,
        };

        update_sm2(&mut item, grade);

        let now_str = Utc::now().to_rfc3339();
        let due_str = item.due_date.to_rfc3339();

        self.conn.execute(
            "UPDATE cards
             SET reps = ?1, interval_days = ?2, ease_factor = ?3, due_date = ?4, last_reviewed = ?5, lapses = ?6
             WHERE id = ?7",
            params![
                item.reps,
                item.interval_days,
                item.ease_factor,
                due_str,
                now_str,
                item.lapses,
                card_id
            ],
        )?;

        self.conn.execute(
            "INSERT INTO review_logs (card_id, grade, reviewed_at, duration_ms)
             VALUES (?1, ?2, ?3, 0)",
            params![card_id, grade as u8, now_str],
        )?;

        Ok(())
    }

    /// Search words matching English OR Portuguese (normalized without accents)
    pub fn search_words(&self, query: &str) -> Result<Vec<WordRow>> {
        let q_clean = query.trim();
        if q_clean.is_empty() {
            let mut stmt = self.conn.prepare(
                "SELECT id, english, phonetic, pos, portuguese, definition, example, cefr_level, is_custom
                 FROM words ORDER BY cefr_level ASC, english ASC LIMIT 60",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(WordRow {
                    id: r.get(0)?,
                    english: r.get(1)?,
                    phonetic: r.get(2)?,
                    pos: r.get(3)?,
                    portuguese: r.get(4)?,
                    definition: r.get(5)?,
                    example: r.get(6)?,
                    cefr_level: r.get(7)?,
                    is_custom: r.get(8)?,
                })
            })?;
            return Ok(rows.filter_map(|r| r.ok()).collect());
        }

        let q_norm = format!("%{}%", normalize_string(q_clean));
        let q_like = format!("%{}%", q_clean.to_lowercase());

        let mut stmt = self.conn.prepare(
            "SELECT id, english, phonetic, pos, portuguese, definition, example, cefr_level, is_custom
             FROM words
             WHERE lower(english) LIKE ?1 OR portuguese_normalized LIKE ?2 OR lower(portuguese) LIKE ?1
             ORDER BY
                CASE
                    WHEN lower(english) = ?3 THEN 1
                    WHEN portuguese_normalized = ?4 THEN 2
                    WHEN lower(english) LIKE ?5 THEN 3
                    ELSE 4
                END,
                cefr_level ASC, english ASC
             LIMIT 60",
        )?;

        let exact_en = q_clean.to_lowercase();
        let exact_norm = normalize_string(q_clean);
        let prefix_en = format!("{}%", exact_en);

        let rows = stmt.query_map(params![q_like, q_norm, exact_en, exact_norm, prefix_en], |r| {
            Ok(WordRow {
                id: r.get(0)?,
                english: r.get(1)?,
                phonetic: r.get(2)?,
                pos: r.get(3)?,
                portuguese: r.get(4)?,
                definition: r.get(5)?,
                example: r.get(6)?,
                cefr_level: r.get(7)?,
                is_custom: r.get(8)?,
            })
        })?;

        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn add_word(
        &self,
        english: &str,
        phonetic: &str,
        pos: &str,
        portuguese: &str,
        definition: &str,
        example: &str,
        cefr_level: u8,
        is_custom: bool,
    ) -> Result<i64> {
        let norm = normalize_string(portuguese);
        self.conn.execute(
            "INSERT INTO words (english, phonetic, pos, portuguese, portuguese_normalized, definition, example, cefr_level, is_custom)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(english) DO UPDATE SET
                phonetic = excluded.phonetic,
                portuguese = excluded.portuguese,
                portuguese_normalized = excluded.portuguese_normalized,
                definition = excluded.definition,
                example = excluded.example",
            params![english, phonetic, pos, portuguese, norm, definition, example, cefr_level, is_custom],
        )?;

        let word_id: i64 = self.conn.last_insert_rowid();

        // Create cards
        let directions = ["pt_to_en", "en_to_pt", "def_to_en", "cloze_to_en"];
        let now_str = Utc::now().to_rfc3339();
        for dir in &directions {
            self.conn.execute(
                "INSERT OR IGNORE INTO cards (word_id, direction, reps, interval_days, ease_factor, due_date, lapses, suspended)
                 VALUES (?1, ?2, 0, 0.0, 2.5, ?3, 0, 0)",
                params![word_id, dir, now_str],
            )?;
        }

        Ok(word_id)
    }

    pub fn update_word(
        &self,
        id: i64,
        english: &str,
        phonetic: &str,
        pos: &str,
        portuguese: &str,
        definition: &str,
        example: &str,
        cefr_level: u8,
    ) -> Result<()> {
        let norm = normalize_string(portuguese);
        self.conn.execute(
            "UPDATE words SET
                english = ?1,
                phonetic = ?2,
                pos = ?3,
                portuguese = ?4,
                portuguese_normalized = ?5,
                definition = ?6,
                example = ?7,
                cefr_level = ?8
             WHERE id = ?9",
            params![english, phonetic, pos, portuguese, norm, definition, example, cefr_level, id],
        )?;
        Ok(())
    }

    pub fn delete_word(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM words WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn delete_custom_word(&self, word_id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM words WHERE id = ?1 AND is_custom = 1", params![word_id])?;
        Ok(())
    }

    pub fn clear_all_custom_words(&self) -> Result<()> {
        self.conn.execute("DELETE FROM words WHERE is_custom = 1", [])?;
        Ok(())
    }

    pub fn reset_all_progress(&self) -> Result<()> {
        let now_str = Utc::now().to_rfc3339();
        self.conn.execute_batch(&format!(
            "DELETE FROM review_logs;
             UPDATE cards SET reps = 0, interval_days = 0.0, ease_factor = 2.5, due_date = '{}', lapses = 0, suspended = 0;",
            now_str
        ))?;
        Ok(())
    }

    pub fn get_cefr_word_count(&self, level: u8) -> Result<i64> {
        let count: i64 = self.conn.query_row(
            "SELECT count(*) FROM words WHERE cefr_level = ?1",
            params![level],
            |r| r.get(0),
        )?;
        Ok(count)
    }

    // ==========================================
    // Decks
    // ==========================================
    pub fn get_decks(&self) -> Result<Vec<DeckRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT d.id, d.name, COUNT(dw.word_id)
             FROM decks d
             LEFT JOIN deck_words dw ON dw.deck_id = d.id
             GROUP BY d.id
             ORDER BY d.name ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(DeckRow {
                id: r.get(0)?,
                name: r.get(1)?,
                word_count: r.get::<_, i64>(2)? as usize,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    pub fn create_deck(&self, name: &str) -> Result<i64> {
        let now_str = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT OR IGNORE INTO decks (name, created_at) VALUES (?1, ?2)",
            params![name.trim(), now_str],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn add_word_to_deck(&self, deck_id: i64, word_id: i64) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO deck_words (deck_id, word_id) VALUES (?1, ?2)",
            params![deck_id, word_id],
        )?;
        Ok(())
    }

    pub fn remove_word_from_deck(&self, deck_id: i64, word_id: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM deck_words WHERE deck_id = ?1 AND word_id = ?2",
            params![deck_id, word_id],
        )?;
        Ok(())
    }

    pub fn get_deck_words(&self, deck_id: i64) -> Result<Vec<WordRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT w.id, w.english, w.phonetic, w.pos, w.portuguese, w.definition, w.example, w.cefr_level, w.is_custom
             FROM words w
             JOIN deck_words dw ON dw.word_id = w.id
             WHERE dw.deck_id = ?1
             ORDER BY w.english ASC",
        )?;
        let rows = stmt.query_map(params![deck_id], |r| {
            Ok(WordRow {
                id: r.get(0)?,
                english: r.get(1)?,
                phonetic: r.get(2)?,
                pos: r.get(3)?,
                portuguese: r.get(4)?,
                definition: r.get(5)?,
                example: r.get(6)?,
                cefr_level: r.get(7)?,
                is_custom: r.get(8)?,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    // ==========================================
    // Stats & Heatmap
    // ==========================================
    pub fn get_stats(&self) -> Result<StatsSummary> {
        let total_reviews: u64 = self
            .conn
            .query_row("SELECT count(*) FROM review_logs", [], |r| r.get(0))
            .unwrap_or(0);

        let correct_reviews: u64 = self
            .conn
            .query_row("SELECT count(*) FROM review_logs WHERE grade >= 3", [], |r| r.get(0))
            .unwrap_or(0);

        let retention_rate = if total_reviews > 0 {
            (correct_reviews as f64 / total_reviews as f64) * 100.0
        } else {
            100.0
        };

        // Level counts: (studied, total)
        let mut level_counts = HashMap::new();
        for level in 1..=6 {
            let total: usize = self
                .conn
                .query_row("SELECT count(*) FROM words WHERE cefr_level = ?1", params![level], |r| r.get(0))
                .unwrap_or(0);
            let studied: usize = self
                .conn
                .query_row(
                    "SELECT count(DISTINCT word_id) FROM cards c JOIN words w ON c.word_id = w.id WHERE w.cefr_level = ?1 AND c.reps > 0",
                    params![level],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            level_counts.insert(level, (studied, total));
        }

        // Weakest words: words with lowest ease factor or highest lapses
        let mut weakest_words = Vec::new();
        let mut w_stmt = self.conn.prepare(
            "SELECT w.english, w.portuguese, MIN(c.ease_factor), MAX(c.lapses)
             FROM words w
             JOIN cards c ON c.word_id = w.id
             WHERE c.reps > 0 OR c.lapses > 0
             GROUP BY w.id
             ORDER BY MIN(c.ease_factor) ASC, MAX(c.lapses) DESC
             LIMIT 5",
        )?;
        let w_rows = w_stmt.query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?;
        for w in w_rows.flatten() {
            weakest_words.push(w);
        }

        // 7-day activity chart
        let mut last_7_days = Vec::new();
        let today = Local::now().date_naive();
        for i in (0..7).rev() {
            let day = today - Duration::days(i);
            let day_start = day.and_hms_opt(0, 0, 0).unwrap().and_local_timezone(Local).unwrap().with_timezone(&Utc).to_rfc3339();
            let day_end = (day + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap().and_local_timezone(Local).unwrap().with_timezone(&Utc).to_rfc3339();

            let count: u64 = self
                .conn
                .query_row(
                    "SELECT count(*) FROM review_logs WHERE reviewed_at >= ?1 AND reviewed_at < ?2",
                    params![day_start, day_end],
                    |r| r.get(0),
                )
                .unwrap_or(0);

            let label = day.format("%a").to_string();
            last_7_days.push((label, count));
        }

        // 12-week heatmap (84 days)
        let mut heatmap_12_weeks = Vec::new();
        for i in (0..84).rev() {
            let day = today - Duration::days(i);
            let day_start = day.and_hms_opt(0, 0, 0).unwrap().and_local_timezone(Local).unwrap().with_timezone(&Utc).to_rfc3339();
            let day_end = (day + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap().and_local_timezone(Local).unwrap().with_timezone(&Utc).to_rfc3339();

            let count: u64 = self
                .conn
                .query_row(
                    "SELECT count(*) FROM review_logs WHERE reviewed_at >= ?1 AND reviewed_at < ?2",
                    params![day_start, day_end],
                    |r| r.get(0),
                )
                .unwrap_or(0);

            heatmap_12_weeks.push((day, count));
        }

        // Streak computation
        let mut streak_days = 0;
        let mut cur_day = today;
        loop {
            let day_start = cur_day.and_hms_opt(0, 0, 0).unwrap().and_local_timezone(Local).unwrap().with_timezone(&Utc).to_rfc3339();
            let day_end = (cur_day + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap().and_local_timezone(Local).unwrap().with_timezone(&Utc).to_rfc3339();
            let count: u64 = self
                .conn
                .query_row(
                    "SELECT count(*) FROM review_logs WHERE reviewed_at >= ?1 AND reviewed_at < ?2",
                    params![day_start, day_end],
                    |r| r.get(0),
                )
                .unwrap_or(0);

            if count > 0 {
                streak_days += 1;
                cur_day -= Duration::days(1);
            } else if cur_day == today {
                // If today has no review yet, check yesterday to continue streak
                cur_day -= Duration::days(1);
            } else {
                break;
            }
        }

        Ok(StatsSummary {
            streak_days,
            total_reviews,
            retention_rate,
            level_counts,
            weakest_words,
            last_7_days,
            heatmap_12_weeks,
        })
    }
}
