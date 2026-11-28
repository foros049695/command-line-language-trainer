use ratatui::style::{Color, Modifier, Style};

pub struct Theme {
    pub bg: Color,
    pub fg: Color,
    pub border: Color,
    pub border_active: Color,
    pub accent: Color,
    pub accent_secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub muted: Color,
    pub selected_bg: Color,
    pub selected_fg: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            bg: Color::Reset,
            fg: Color::Rgb(0xef, 0xdf, 0xdb), // Noctalia foreground
            border: Color::Rgb(0x46, 0x35, 0x31), // Noctalia inactive border
            border_active: Color::Rgb(0xff, 0xb5, 0x9f), // Noctalia peach/coral active border
            accent: Color::Rgb(0xff, 0xb5, 0x9f),
            accent_secondary: Color::Rgb(0xf7, 0xba, 0x88),
            success: Color::Rgb(0xb7, 0xcf, 0x95), // Noctalia soft green
            warning: Color::Rgb(0xf7, 0xba, 0x88), // Noctalia warm peach
            error: Color::Rgb(0xff, 0xb4, 0xab),   // Noctalia coral red
            muted: Color::Rgb(0x80, 0x74, 0x6f),
            selected_bg: Color::Rgb(0xff, 0xb5, 0x9f),
            selected_fg: Color::Rgb(0x5a, 0x1b, 0x07),
        }
    }
}

impl Theme {
    pub fn normal_text(&self) -> Style {
        Style::default().fg(self.fg)
    }

    pub fn muted_text(&self) -> Style {
        Style::default().fg(self.muted)
    }

    pub fn active_border(&self) -> Style {
        Style::default().fg(self.border_active)
    }

    pub fn inactive_border(&self) -> Style {
        Style::default().fg(self.border)
    }

    pub fn selected_item(&self) -> Style {
        Style::default()
            .bg(self.selected_bg)
            .fg(self.selected_fg)
            .add_modifier(Modifier::BOLD)
    }

    pub fn highlighted(&self) -> Style {
        Style::default()
            .fg(self.accent)
            .add_modifier(Modifier::BOLD)
    }
}
