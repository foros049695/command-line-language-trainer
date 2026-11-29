use anyhow::Result;
use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KittyImagePlacement {
    pub path: PathBuf,
    pub col: u16,
    pub row: u16,
    pub cols: u16,
    pub rows: u16,
}

#[derive(Clone)]
pub struct ImageManager {
    image_dir: PathBuf,
}

impl ImageManager {
    pub fn new() -> Self {
        let image_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("clt")
            .join("images");
        let _ = std::fs::create_dir_all(&image_dir);
        Self { image_dir }
    }

    pub fn is_abstract_word(word: &str) -> bool {
        let clean = word.trim().to_lowercase();
        const ABSTRACT_WORDS: &[&str] = &[
            "about", "above", "across", "after", "again", "against", "almost", "already", "also", "although",
            "always", "am", "among", "and", "another", "any", "are", "around", "as", "at", "back", "be",
            "because", "been", "before", "behind", "below", "between", "both", "but", "by", "can", "could",
            "did", "do", "does", "down", "during", "each", "either", "else", "even", "ever", "every", "for",
            "from", "get", "give", "go", "had", "has", "have", "he", "her", "here", "him", "his", "how", "i",
            "if", "in", "into", "is", "it", "its", "just", "like", "may", "me", "might", "more", "most", "much",
            "must", "my", "neither", "never", "no", "nor", "not", "now", "of", "off", "often", "on", "only",
            "or", "other", "our", "out", "over", "quite", "really", "same", "shall", "she", "should", "since",
            "so", "some", "still", "such", "than", "that", "the", "their", "them", "then", "there", "these",
            "they", "this", "those", "though", "through", "till", "to", "too", "under", "until", "up", "upon",
            "us", "very", "was", "we", "well", "were", "what", "when", "where", "which", "while", "who", "whom",
            "whose", "why", "will", "with", "within", "without", "would", "yes", "yet", "you", "your"
        ];
        ABSTRACT_WORDS.contains(&clean.as_str()) || clean.len() <= 2
    }

    pub fn get_image_path(&self, word: &str) -> PathBuf {
        let clean = word.trim().to_lowercase();
        self.image_dir.join(format!("{}.jpg", clean))
    }

    pub fn has_image(&self, word: &str) -> bool {
        if Self::is_abstract_word(word) {
            return false;
        }
        let p = self.get_image_path(word);
        p.is_file() && std::fs::metadata(&p).map(|m| m.len() > 1000).unwrap_or(false)
    }

    pub fn open_image(&self, word: &str) {
        if Self::is_abstract_word(word) {
            return;
        }
        let path = self.get_image_path(word);
        if self.has_image(word) {
            let _ = open::that(&path);
        } else {
            // Attempt to download then open
            if self.ensure_image_downloaded(word) {
                let _ = open::that(&path);
            }
        }
    }

    pub fn prefetch_async(&self, words: Vec<String>) {
        let mgr = self.clone();
        std::thread::spawn(move || {
            for w in words {
                let _ = mgr.ensure_image_downloaded(&w);
            }
        });
    }

    /// Tries to fetch a real photo for the word from Wikipedia or Wikimedia Commons if not cached locally.
    pub fn ensure_image_downloaded(&self, word: &str) -> bool {
        if Self::is_abstract_word(word) {
            return false;
        }
        if self.has_image(word) {
            return true;
        }

        let clean = word.trim().to_lowercase();
        let target = self.get_image_path(&clean);

        let mut candidates = vec![clean.clone()];
        if clean.contains(' ') {
            let parts: Vec<&str> = clean.split_whitespace().collect();
            if let Some(first) = parts.first() {
                candidates.push(first.to_string());
            }
            if let Some(last) = parts.last() {
                candidates.push(last.to_string());
            }
        }
        if clean.ends_with("ing") && clean.len() > 4 {
            candidates.push(clean[..clean.len() - 3].to_string());
        }

        for cand in candidates {
            // 1. Wikipedia Summary
            let wiki_slug = cand.replace(' ', "_");
            let wiki_url = format!("https://en.wikipedia.org/api/rest_v1/page/summary/{}", wiki_slug);
            if let Ok(resp) = ureq::get(&wiki_url)
                .set("User-Agent", "CLT-Trainer/1.0 (clt@nix.project; mailto:contact@nix.project)")
                .timeout(std::time::Duration::from_secs(3))
                .call()
            {
                if let Ok(json) = resp.into_json::<serde_json::Value>() {
                    if let Some(src) = json["thumbnail"]["source"].as_str().or_else(|| json["originalimage"]["source"].as_str()) {
                        if let Ok(img_resp) = ureq::get(src)
                            .set("User-Agent", "CLT-Trainer/1.0 (clt@nix.project)")
                            .timeout(std::time::Duration::from_secs(4))
                            .call()
                        {
                            let mut bytes = Vec::new();
                            if std::io::Read::read_to_end(&mut img_resp.into_reader(), &mut bytes).is_ok() && bytes.len() > 1000 {
                                if std::fs::write(&target, &bytes).is_ok() {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }

            // 2. Wikimedia Commons search
            let comm_query = cand.replace(' ', "+");
            let commons_url = format!(
                "https://commons.wikimedia.org/w/api.php?action=query&generator=search&gsrsearch={}&gsrnamespace=6&gsrlimit=1&prop=imageinfo&iiprop=url&iiurlwidth=600&format=json",
                comm_query
            );
            if let Ok(resp) = ureq::get(&commons_url)
                .set("User-Agent", "CLT-Trainer/1.0 (clt@nix.project)")
                .timeout(std::time::Duration::from_secs(3))
                .call()
            {
                if let Ok(json) = resp.into_json::<serde_json::Value>() {
                    if let Some(pages) = json["query"]["pages"].as_object() {
                        for (_k, v) in pages {
                            if let Some(thumb) = v["imageinfo"][0]["thumburl"].as_str().or_else(|| v["imageinfo"][0]["url"].as_str()) {
                                if let Ok(img_resp) = ureq::get(thumb)
                                    .set("User-Agent", "CLT-Trainer/1.0 (clt@nix.project)")
                                    .timeout(std::time::Duration::from_secs(4))
                                    .call()
                                {
                                    let mut bytes = Vec::new();
                                    if std::io::Read::read_to_end(&mut img_resp.into_reader(), &mut bytes).is_ok() && bytes.len() > 1000 {
                                        if std::fs::write(&target, &bytes).is_ok() {
                                            return true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        false
    }

    /// Checks if current terminal supports high-resolution Kitty Graphics Protocol
    pub fn supports_kitty_graphics() -> bool {
        if std::env::var("KITTY_WINDOW_ID").is_ok() {
            return true;
        }
        if let Ok(term) = std::env::var("TERM") {
            if term.contains("kitty") || term.contains("ghostty") || term.contains("wezterm") {
                return true;
            }
        }
        if let Ok(prog) = std::env::var("TERM_PROGRAM") {
            if prog.contains("kitty") || prog.contains("ghostty") || prog.contains("WezTerm") {
                return true;
            }
        }
        Self::is_kitty_ancestor()
    }

    fn is_kitty_ancestor() -> bool {
        let mut pid = std::process::id();
        for _ in 0..10 {
            let stat_path = format!("/proc/{}/stat", pid);
            if let Ok(content) = std::fs::read_to_string(&stat_path) {
                let parts: Vec<&str> = content.split_whitespace().collect();
                if parts.len() > 3 {
                    let comm = parts[1];
                    if comm.contains("kitty") {
                        return true;
                    }
                    if let Ok(ppid) = parts[3].parse::<u32>() {
                        if ppid <= 1 {
                            break;
                        }
                        pid = ppid;
                        continue;
                    }
                }
            }
            break;
        }
        false
    }

    /// Renders a crisp high-resolution image using Kitty Graphics Protocol directly inside terminal cell area
    pub fn render_kitty_image(path: &Path, col: u16, row: u16, cols: u16, rows: u16) -> Result<()> {
        if !path.exists() {
            return Ok(());
        }

        let dyn_img = match image::open(path) {
            Ok(img) => img,
            Err(_) => return Ok(()),
        };

        let max_px_w = (cols as u32 * 20).clamp(320, 800);
        let max_px_h = (rows as u32 * 40).clamp(240, 600);
        let resized = dyn_img.resize(max_px_w, max_px_h, image::imageops::FilterType::Lanczos3);

        let mut png_bytes = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut png_bytes);
        resized.write_to(&mut cursor, image::ImageFormat::Png)?;

        let b64 = Self::base64_encode(&png_bytes);
        let chunk_size = 4096;
        let chunks: Vec<&str> = b64
            .as_bytes()
            .chunks(chunk_size)
            .map(|c| std::str::from_utf8(c).unwrap_or(""))
            .collect();

        let mut stdout = std::io::stdout().lock();
        write!(stdout, "\x1b[{};{}H", row, col)?;

        for (i, chunk) in chunks.iter().enumerate() {
            let is_last = i == chunks.len() - 1;
            let m = if is_last { 0 } else { 1 };
            if i == 0 {
                write!(
                    stdout,
                    "\x1b_Ga=T,f=100,t=d,c={},r={},q=2,m={};{}\x1b\\",
                    cols, rows, m, chunk
                )?;
            } else {
                write!(stdout, "\x1b_Gm={};{}\x1b\\", m, chunk)?;
            }
        }

        stdout.flush()?;
        Ok(())
    }

    pub fn clear_kitty_graphics() -> Result<()> {
        let mut stdout = std::io::stdout().lock();
        write!(stdout, "\x1b_Ga=d,d=a\x1b\\")?;
        stdout.flush()?;
        Ok(())
    }

    fn base64_encode(data: &[u8]) -> String {
        const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
        for chunk in data.chunks(3) {
            let b0 = chunk[0] as usize;
            let b1 = if chunk.len() > 1 { chunk[1] as usize } else { 0 };
            let b2 = if chunk.len() > 2 { chunk[2] as usize } else { 0 };
            let triple = (b0 << 16) | (b1 << 8) | b2;
            out.push(TABLE[(triple >> 18) & 0x3F] as char);
            out.push(TABLE[(triple >> 12) & 0x3F] as char);
            if chunk.len() > 1 {
                out.push(TABLE[(triple >> 6) & 0x3F] as char);
            } else {
                out.push('=');
            }
            if chunk.len() > 2 {
                out.push(TABLE[triple & 0x3F] as char);
            } else {
                out.push('=');
            }
        }
        out
    }

    fn sharpen_image(img: &image::RgbImage) -> image::RgbImage {
        let (w, h) = (img.width(), img.height());
        if w < 3 || h < 3 {
            return img.clone();
        }

        let mut out = img.clone();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let center = img.get_pixel(x, y);
                let up = img.get_pixel(x, y - 1);
                let down = img.get_pixel(x, y + 1);
                let left = img.get_pixel(x - 1, y);
                let right = img.get_pixel(x + 1, y);

                let mut new_px = [0u8; 3];
                for c in 0..3 {
                    let val = 5 * center[c] as i32
                        - up[c] as i32
                        - down[c] as i32
                        - left[c] as i32
                        - right[c] as i32;
                    new_px[c] = val.clamp(0, 255) as u8;
                }
                out.put_pixel(x, y, image::Rgb(new_px));
            }
        }
        out
    }

    /// Fallback: Renders photorealistic half-block ANSI pixels when Kitty Graphics Protocol is not available.
    pub fn get_visual_lines(&self, word: &str, _cefr_level: u8, max_w: u16, max_h: u16) -> Vec<Line<'static>> {
        let clean = word.trim().to_lowercase();
        if Self::is_abstract_word(&clean) {
            return Vec::new();
        }

        let path = self.get_image_path(&clean);

        if self.has_image(&clean) {
            if let Ok(img) = image::open(&path) {
                let rgb = img.to_rgb8();
                let orig_w = rgb.width() as f32;
                let orig_h = rgb.height() as f32;

                if orig_w > 0.0 && orig_h > 0.0 {
                    let aspect = orig_w / orig_h;

                    let available_w = (max_w as f32).max(24.0).min(68.0);
                    let available_h_chars = (max_h as f32).max(8.0).min(20.0);
                    let available_h_pixels = available_h_chars * 2.0;

                    let (target_w, target_h_pixels) = if available_w / available_h_pixels > aspect {
                        let h_px = available_h_pixels;
                        let w_px = (h_px * aspect).round().max(18.0).min(available_w);
                        (w_px as u32, h_px as u32)
                    } else {
                        let w_px = available_w;
                        let h_px = (w_px / aspect).round().max(12.0).min(available_h_pixels);
                        (w_px as u32, h_px as u32)
                    };

                    let target_h_pixels = (target_h_pixels + 1) & !1;

                    let resized = image::imageops::resize(
                        &rgb,
                        target_w,
                        target_h_pixels,
                        image::imageops::FilterType::Lanczos3,
                    );

                    let sharpened = Self::sharpen_image(&resized);

                    let mut lines = Vec::new();
                    for y in (0..target_h_pixels).step_by(2) {
                        let mut spans = Vec::new();
                        for x in 0..target_w {
                            let top = sharpened.get_pixel(x, y);
                            let bot = sharpened.get_pixel(x, y + 1);

                            let fg = Color::Rgb(top[0], top[1], top[2]);
                            let bg = Color::Rgb(bot[0], bot[1], bot[2]);

                            spans.push(Span::styled("▀", Style::default().fg(fg).bg(bg)));
                        }
                        lines.push(Line::from(spans));
                    }

                    if !lines.is_empty() {
                        return lines;
                    }
                }
            }
        }

        Vec::new()
    }
}
