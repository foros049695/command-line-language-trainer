use anyhow::Result;

use clt::config::Config;
use clt::db::Database;
use clt::ui::app_state::AppState;
use clt::ui::run_tui;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        match args[1].as_str() {
            "--version" | "-v" => {
                println!("Command Line Language Trainer v0.1.0");
                println!("CEFR A1–C2 English vocabulary trainer with SM-2 spaced repetition");
                return Ok(());
            }
            "--help" | "-h" => {
                println!("Command Line Language Trainer");
                println!();
                println!("USAGE:");
                println!("    clt [OPTIONS]");
                println!();
                println!("OPTIONS:");
                println!("    -h, --help       Print help information");
                println!("    -v, --version    Print version information");
                println!();
                println!("DATA:");
                println!("    SQLite DB:  ~/.local/share/clt/trainer.db");
                println!("    Config:     ~/.config/clt/config.toml");
                println!();
                println!("FEATURES:");
                println!("    • CEFR Levels A1–C2 with authentic Oxford vocab");
                println!("    • SM-2 Spaced Repetition Algorithm with typo tolerance");
                println!("    • Multi-directional flashcards (PT ↔ EN, Cloze, Definition)");
                println!("    • Portuguese-English instant lookup (e.g. 'onibus' -> 'bus')");
                println!("    • Online Oxford Learner's Dictionary integration");
                println!("    • Custom word decks and 12-week activity heatmap");
                return Ok(());
            }
            _ => {}
        }
    }

    let config = Config::load();
    let db_path = config.database_path.clone().unwrap_or_else(Config::default_db_path);

    let db = Database::open(&db_path)?;
    let state = AppState::new(db, config);

    run_tui(state)?;
    Ok(())
}
