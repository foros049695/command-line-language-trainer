pub mod app_state;
pub mod events;
pub mod render;
pub mod theme;

use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::stdout;
use std::time::Duration;

use crate::ui::app_state::AppState;
use crate::ui::events::handle_key_event;
use crate::ui::render::render_app;

pub fn run_tui(mut state: AppState) -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let tick_rate = Duration::from_millis(33); // ~30 fps
    let mut last_tick = std::time::Instant::now();

    while !state.should_quit {
        terminal.draw(|f| render_app(f, &state))?;

        if crate::image::ImageManager::supports_kitty_graphics() {
            let pending = state.pending_kitty_image.borrow().clone();
            match pending {
                Some(req) => {
                    let need_render = match &state.rendered_kitty_image {
                        Some((p, c, r, w, h)) => {
                            p != &req.path || *c != req.col || *r != req.row || *w != req.cols || *h != req.rows
                        }
                        None => true,
                    };
                    if need_render {
                        let _ = crate::image::ImageManager::clear_kitty_graphics();
                        let _ = crate::image::ImageManager::render_kitty_image(
                            &req.path, req.col, req.row, req.cols, req.rows,
                        );
                        state.rendered_kitty_image = Some((req.path, req.col, req.row, req.cols, req.rows));
                    }
                }
                None => {
                    if state.rendered_kitty_image.is_some() {
                        let _ = crate::image::ImageManager::clear_kitty_graphics();
                        state.rendered_kitty_image = None;
                    }
                }
            }
        }

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key_event(&mut state, key)?;
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = std::time::Instant::now();
        }
    }

    let _ = crate::image::ImageManager::clear_kitty_graphics();
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
