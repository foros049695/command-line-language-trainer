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

    pub fn get_image_path(&self, word: &str) -> PathBuf {
        let clean = word.trim().to_lowercase();
        self.image_dir.join(format!("{}.jpg", clean))
    }

    pub fn has_image(&self, word: &str) -> bool {
        self.get_image_path(word).exists()
    }

    pub fn open_image(&self, word: &str) {
        let path = self.get_image_path(word);
        if path.exists() {
            let _ = open::that(&path);
        }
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
