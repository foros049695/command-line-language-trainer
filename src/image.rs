use anyhow::Result;
use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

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
    in_flight: Arc<Mutex<HashSet<String>>>,
    attempted_failed: Arc<Mutex<HashSet<String>>>,
}

impl ImageManager {
    pub fn new() -> Self {
        let image_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("clt")
            .join("images");
        let _ = std::fs::create_dir_all(&image_dir);
        Self {
            image_dir,
            in_flight: Arc::new(Mutex::new(HashSet::new())),
            attempted_failed: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub fn is_abstract_word(word: &str) -> bool {
        let clean = word.trim().to_lowercase();
        const ABSTRACT_WORDS: &[&str] = &[
            "a.m.", "ability", "able", "about", "above", "according", "according to", "accordingly",
            "across", "actually", "after", "again", "against", "almost", "already", "alright", "also",
            "although", "always", "am", "among", "an", "and", "another", "any", "anyway", "apparently",
            "approximately", "are", "around", "as", "at", "back", "basically", "be", "because", "been",
            "before", "behind", "below", "between", "both", "but", "by", "can", "certainly", "clearly",
            "completely", "consequently", "could", "definitely", "did", "directly", "do", "does", "down",
            "during", "each", "effectively", "either", "else", "especially", "essentially", "even",
            "eventually", "ever", "every", "exactly", "extremely", "fairly", "finally", "for",
            "frequently", "from", "generally", "get", "give", "go", "gradually", "greatly", "had",
            "hardly", "has", "have", "he", "her", "here", "him", "his", "hopefully", "how", "i", "if",
            "immediately", "importantly", "in", "increasingly", "indeed", "initially", "instead", "into",
            "is", "it", "its", "just", "largely", "lately", "like", "likely", "literally", "mainly",
            "may", "me", "meanwhile", "merely", "might", "more", "most", "mostly", "much", "must", "my",
            "namely", "naturally", "nearly", "necessarily", "neither", "never", "nevertheless", "no",
            "nonetheless", "nor", "normally", "not", "now", "o'clock", "obviously", "occasionally", "of",
            "off", "often", "ok", "okay", "on", "only", "or", "originally", "other", "otherwise", "our",
            "out", "over", "overall", "p.m.", "particularly", "partly", "perhaps", "possibly",
            "presumably", "previously", "primarily", "probably", "properly", "quite", "rarely", "rather",
            "readily", "really", "recently", "regardless", "relatively", "remarkably", "respectively",
            "roughly", "same", "scarcely", "seemingly", "seldom", "seriously", "shall", "she", "should",
            "significantly", "similarly", "simply", "since", "slightly", "so", "solely", "some",
            "somewhat", "specifically", "still", "strongly", "subsequently", "such", "suddenly",
            "sufficiently", "supposedly", "surely", "technically", "temporarily", "than", "that", "the",
            "their", "them", "then", "there", "therefore", "these", "they", "this", "thoroughly", "those",
            "though", "through", "thus", "till", "to", "too", "totally", "truly", "typically",
            "ultimately", "under", "undoubtedly", "unfortunately", "unlikely", "until", "up", "upon",
            "us", "usually", "very", "virtually", "was", "we", "well", "were", "what", "when", "where",
            "which", "while", "who", "whom", "whose", "why", "widely", "will", "with", "within",
            "without", "would", "yes", "yet", "you", "your"
        ];
        ABSTRACT_WORDS.contains(&clean.as_str()) || clean.len() <= 2
    }

    pub fn is_visualizable(word: &str, pos: &str) -> bool {
        if Self::is_abstract_word(word) {
            return false;
        }
        let pos_clean = pos.trim().to_lowercase();
        if pos_clean.is_empty() {
            return true;
        }
        let tokens: Vec<&str> = pos_clean
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        if tokens.is_empty() {
            return true;
        }
        // Only skip if ALL POS tags are non-visual grammatical categories
        let all_non_visual = tokens.iter().all(|t| {
            matches!(
                *t,
                "adv" | "adverb" | "prep" | "preposition" | "conj" | "conjunction"
                    | "pron" | "pronoun" | "det" | "determiner" | "article"
                    | "interj" | "interjection" | "part" | "auxiliary" | "modal"
            )
        });
        !all_non_visual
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

    pub fn has_image_for(&self, word: &str, pos: &str) -> bool {
        if !Self::is_visualizable(word, pos) {
            return false;
        }
        self.has_image(word)
    }

    pub fn open_image(&self, word: &str) {
        if Self::is_abstract_word(word) {
            return;
        }
        let path = self.get_image_path(word);
        if self.has_image(word) {
            let _ = open::that(&path);
        } else {
            if self.ensure_image_downloaded(word) {
                let _ = open::that(&path);
            }
        }
    }

    pub fn prefetch_async(&self, words: Vec<String>) {
        let to_fetch: Vec<String> = {
            let mut in_flight = self.in_flight.lock().unwrap();
            let failed = self.attempted_failed.lock().unwrap();
            let mut list = Vec::new();
            for w in words {
                let clean = w.trim().to_lowercase();
                if clean.is_empty()
                    || Self::is_abstract_word(&clean)
                    || self.has_image(&clean)
                    || in_flight.contains(&clean)
                    || failed.contains(&clean)
                {
                    continue;
                }
                in_flight.insert(clean.clone());
                list.push(w);
            }
            list
        };

        if to_fetch.is_empty() {
            return;
        }

        let mgr = self.clone();
        std::thread::spawn(move || {
            for w in to_fetch {
                let clean = w.trim().to_lowercase();
                let ok = mgr.ensure_image_downloaded(&w);
                {
                    let mut in_flight = mgr.in_flight.lock().unwrap();
                    in_flight.remove(&clean);
                }
                if !ok {
                    let mut failed = mgr.attempted_failed.lock().unwrap();
                    failed.insert(clean);
                }
            }
        });
    }

    fn is_bad_wiki_summary(word: &str, json: &serde_json::Value) -> bool {
        if json["type"].as_str() == Some("disambiguation") {
            return true;
        }
        // For lowercase common words, reject people/media/place articles that aren't the concept
        let is_proper = word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false);
        if !is_proper {
            if let Some(desc) = json["description"].as_str() {
                let d = desc.to_lowercase();
                const BAD_DESCS: &[&str] = &[
                    "film", "album", "song", "single by", "band", "singer", "musician",
                    "rapper", "actor", "actress", "writer", "author", "politician",
                    "footballer", "player", "novel", "book by", "television", "tv series",
                    "video game", "surname", "given name", "commune in", "village in",
                    "municipality", "populated place", "disambiguation", "comics", "manga",
                    "episode", "software", "company", "brand",
                ];
                if BAD_DESCS.iter().any(|b| d.contains(b)) {
                    return true;
                }
            }
        }
        false
    }

    fn download_valid_image(url: &str, target: &Path) -> bool {
        let lower_url = url.to_lowercase();
        if lower_url.ends_with(".svg") || lower_url.ends_with(".pdf") || lower_url.ends_with(".djvu") {
            return false;
        }
        if let Ok(img_resp) = ureq::get(url)
            .set("User-Agent", "CLT-Trainer/1.0 (clt@nix.project; mailto:contact@nix.project)")
            .timeout(std::time::Duration::from_secs(5))
            .call()
        {
            let mut bytes = Vec::new();
            if std::io::Read::read_to_end(&mut img_resp.into_reader(), &mut bytes).is_ok()
                && bytes.len() > 2000
                && image::load_from_memory(&bytes).is_ok()
            {
                return std::fs::write(target, &bytes).is_ok();
            }
        }
        false
    }

    /// Tries to fetch a verified photo for the word from Wikipedia or Wikimedia Commons if not cached locally.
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
        if clean.ends_with("ing") && clean.len() > 5 && !clean.contains(' ') {
            candidates.push(clean[..clean.len() - 3].to_string());
        }

        for cand in candidates {
            // 1. Wikipedia Summary (with disambiguation & media/person filtering)
            let wiki_slug = cand.replace(' ', "_");
            let wiki_url = format!("https://en.wikipedia.org/api/rest_v1/page/summary/{}", wiki_slug);
            if let Ok(resp) = ureq::get(&wiki_url)
                .set("User-Agent", "CLT-Trainer/1.0 (clt@nix.project; mailto:contact@nix.project)")
                .timeout(std::time::Duration::from_secs(3))
                .call()
            {
                if let Ok(json) = resp.into_json::<serde_json::Value>() {
                    if !Self::is_bad_wiki_summary(word.trim(), &json) {
                        if let Some(src) = json["thumbnail"]["source"]
                            .as_str()
                            .or_else(|| json["originalimage"]["source"].as_str())
                        {
                            if Self::download_valid_image(src, &target) {
                                return true;
                            }
                        }
                    }
                }
            }

            // 2. Wikimedia Commons search (bitmap only, JPEG/PNG >= 200x200, no logos/icons)
            let comm_query = format!("{} filetype:bitmap", cand).replace(' ', "+");
            let commons_url = format!(
                "https://commons.wikimedia.org/w/api.php?action=query&generator=search&gsrsearch={}&gsrnamespace=6&gsrlimit=5&prop=imageinfo&iiprop=url|mime|size&iiurlwidth=600&format=json",
                comm_query
            );
            if let Ok(resp) = ureq::get(&commons_url)
                .set("User-Agent", "CLT-Trainer/1.0 (clt@nix.project; mailto:contact@nix.project)")
                .timeout(std::time::Duration::from_secs(3))
                .call()
            {
                if let Ok(json) = resp.into_json::<serde_json::Value>() {
                    if let Some(pages) = json["query"]["pages"].as_object() {
                        for (_k, v) in pages {
                            let title = v["title"].as_str().unwrap_or("").to_lowercase();
                            if title.contains("logo")
                                || title.contains("icon")
                                || title.contains("signature")
                                || title.contains("coat_of_arms")
                                || title.contains("coat of arms")
                            {
                                continue;
                            }
                            let info = &v["imageinfo"][0];
                            let mime = info["mime"].as_str().unwrap_or("");
                            if mime != "image/jpeg" && mime != "image/png" {
                                continue;
                            }
                            let w = info["width"].as_u64().unwrap_or(0);
                            let h = info["height"].as_u64().unwrap_or(0);
                            if w < 200 || h < 200 {
                                continue;
                            }
                            if let Some(thumb) = info["thumburl"]
                                .as_str()
                                .or_else(|| info["url"].as_str())
                            {
                                if Self::download_valid_image(thumb, &target) {
                                    return true;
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
