use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};
use std::path::PathBuf;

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
        ABSTRACT_WORDS.contains(&clean.as_str())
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

        // Try Wikipedia Page Summary
        let wiki_url = format!("https://en.wikipedia.org/api/rest_v1/page/summary/{}", clean);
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
                        if img_resp.into_reader().read_to_end(&mut bytes).is_ok() && bytes.len() > 1000 {
                            if std::fs::write(&target, &bytes).is_ok() {
                                return true;
                            }
                        }
                    }
                }
            }
        }

        // Try Wikimedia Commons search
        let commons_url = format!(
            "https://commons.wikimedia.org/w/api.php?action=query&generator=search&gsrsearch={}&gsrnamespace=6&gsrlimit=1&prop=imageinfo&iiprop=url&iiurlwidth=500&format=json",
            clean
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
                                if img_resp.into_reader().read_to_end(&mut bytes).is_ok() && bytes.len() > 1000 {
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

        false
    }

    /// Renders photorealistic half-block ANSI pixels if local image exists.
    /// If no image exists or if the word is abstract, returns an empty vector (no dummy boxes).
    pub fn get_visual_lines(&self, word: &str, _cefr_level: u8, max_w: u16, max_h: u16) -> Vec<Line<'static>> {
        let clean = word.trim().to_lowercase();
        if Self::is_abstract_word(&clean) {
            return Vec::new();
        }

        let path = self.get_image_path(&clean);

        if self.has_image(&clean) {
            if let Ok(img) = image::open(&path) {
                let rgb = img.to_rgb8();
                let width = max_w.min(32).max(18) as u32;
                let height = max_h.min(8).max(5) as u32;

                let resized = image::imageops::resize(
                    &rgb,
                    width,
                    height * 2,
                    image::imageops::FilterType::Triangle,
                );

                let mut lines = Vec::new();
                for y in (0..height * 2).step_by(2) {
                    let mut spans = Vec::new();
                    for x in 0..width {
                        let top = resized.get_pixel(x, y);
                        let bot = resized.get_pixel(x, y + 1);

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

        // Return empty vector when no real image exists (no dummy ASCII box)
        Vec::new()
    }

    /// Returns high-contrast Unicode / ASCII block art representation for the vocabulary item.
    pub fn get_visual_icon(&self, word: &str, cefr_level: u8) -> &'static [&'static str] {
        let w = word.trim().to_lowercase();
        match w.as_str() {
            "apple" => &[
                "      .---.    ",
                "     /     \\   ",
                "    | (•) (•)|  ",
                "     \\  _  /   ",
                "      '---'    ",
            ],
            "bus" => &[
                "   .-----------.  ",
                "   | [ ] [ ] | |  ",
                "   |---------|-|  ",
                "   '-(o)---(o)-'  ",
            ],
            "house" => &[
                "       /\\       ",
                "      /  \\      ",
                "     /____\\     ",
                "     | [] |     ",
                "     |__|_|     ",
            ],
            "water" => &[
                "       ,~.      ",
                "      /   \\     ",
                "     (     )    ",
                "      `---'     ",
            ],
            "family" => &[
                "     o   O   o  ",
                "    /|\\ /|\\ /|\\ ",
                "    / \\ / \\ / \\ ",
            ],
            "book" => &[
                "     .-----.    ",
                "    /     /|    ",
                "   +-----+ |    ",
                "   | NIX | /    ",
                "   +-----+'     ",
            ],
            "car" => &[
                "      .----.    ",
                "   .-'      '-. ",
                "   '-(o)---(o)-' ",
            ],
            "cat" => &[
                "     /\\_/\\      ",
                "    ( o.o )     ",
                "     > ^ <      ",
            ],
            "dog" => &[
                "     / \\__      ",
                "    (    @\\___  ",
                "    /         O ",
                "   /   (_____/  ",
            ],
            "music" => &[
                "     ♪   ♫      ",
                "     |   |\\     ",
                "     |   |      ",
                "     ●   ●      ",
            ],
            "sun" => &[
                "     \\  |  /    ",
                "   -- ( O ) --  ",
                "     /  |  \\    ",
            ],
            "tree" => &[
                "      .&&&.     ",
                "     &&&&&&&    ",
                "      '\\ /'     ",
                "        |       ",
            ],
            "coffee" => &[
                "      ( (       ",
                "       ) )      ",
                "     .-----.    ",
                "     |     |_)  ",
                "     `-----'    ",
            ],
            "money" => &[
                "    .-------.   ",
                "    |  [$]  |   ",
                "    '-------'   ",
            ],
            "airport" | "passport" => &[
                "       _|_      ",
                "   ---/-o-\\---  ",
                "      /   \\     ",
            ],
            "bicycle" => &[
                "      __o       ",
                "    _ \\<,_      ",
                "   (_)/ (_)     ",
            ],
            "hospital" => &[
                "     +-----+    ",
                "     | [+] |    ",
                "     +-----+    ",
            ],
            "bridge" => &[
                "    /\\______/\\  ",
                "   /__||||||__\\ ",
                "  ~~~~~~~~~~~~~~~~",
            ],
            "message" => &[
                "    +---------+ ",
                "    |\\       /| ",
                "    | +-----+ | ",
                "    +---------+ ",
            ],
            "knowledge" | "technology" | "freedom" => &[
                "      .---.     ",
                "     (  *  )    ",
                "      '-.-'     ",
                "       /|\\      ",
            ],
            _ => match cefr_level {
                1 => &[
                    "    ┌─────────┐ ",
                    "    │ CEFR A1 │ ",
                    "    │  FOUND. │ ",
                    "    └─────────┘ ",
                ],
                2 => &[
                    "    ┌─────────┐ ",
                    "    │ CEFR A2 │ ",
                    "    │ ELEMENT │ ",
                    "    └─────────┘ ",
                ],
                3 => &[
                    "    ┌─────────┐ ",
                    "    │ CEFR B1 │ ",
                    "    │ INTERM. │ ",
                    "    └─────────┘ ",
                ],
                4 => &[
                    "    ┌─────────┐ ",
                    "    │ CEFR B2 │ ",
                    "    │ FLUENCY │ ",
                    "    └─────────┘ ",
                ],
                5 => &[
                    "    ┌─────────┐ ",
                    "    │ CEFR C1 │ ",
                    "    │ ADVANCE │ ",
                    "    └─────────┘ ",
                ],
                _ => &[
                    "    ┌─────────┐ ",
                    "    │ CEFR C2 │ ",
                    "    │ MASTERY │ ",
                    "    └─────────┘ ",
                ],
            },
        }
    }
}
