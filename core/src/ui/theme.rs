use ratatui::style::{Color, Modifier, Style};
use std::sync::atomic::{AtomicUsize, Ordering};

static ACTIVE_THEME: AtomicUsize = AtomicUsize::new(0);

/// Color palette for the application.
pub struct Theme;

impl Theme {
    pub fn set_theme(name: &str) {
        let val = match name {
            "light" => 1,
            "high_contrast" => 2,
            _ => 0, // default dark
        };
        ACTIVE_THEME.store(val, Ordering::SeqCst);
    }

    fn current() -> usize {
        ACTIVE_THEME.load(Ordering::SeqCst)
    }

    // Backgrounds
    pub fn bg() -> Color {
        match Self::current() {
            1 => Color::Rgb(240, 240, 245),
            2 => Color::Rgb(0, 0, 0),
            _ => Color::Rgb(22, 22, 30),
        }
    }
    pub fn surface() -> Color {
        match Self::current() {
            1 => Color::Rgb(255, 255, 255),
            2 => Color::Rgb(0, 0, 0),
            _ => Color::Rgb(30, 32, 44),
        }
    }
    pub fn surface_bright() -> Color {
        match Self::current() {
            1 => Color::Rgb(220, 220, 230),
            2 => Color::Rgb(255, 255, 255),
            _ => Color::Rgb(42, 45, 62),
        }
    }

    // Primary accent (violet-blue)
    pub fn primary() -> Color {
        match Self::current() {
            1 => Color::Rgb(100, 80, 200),
            2 => Color::Rgb(0, 255, 0), // very bright terminal green
            _ => Color::Rgb(138, 120, 255),
        }
    }
    pub fn primary_dim() -> Color {
        match Self::current() {
            1 => Color::Rgb(130, 110, 220),
            2 => Color::Rgb(0, 150, 0),
            _ => Color::Rgb(90, 78, 170),
        }
    }

    // Success / Error / Warning
    pub fn success() -> Color {
        match Self::current() {
            2 => Color::Rgb(0, 255, 0),
            _ => Color::Rgb(80, 220, 140),
        }
    }
    pub fn error() -> Color {
        match Self::current() {
            2 => Color::Rgb(255, 0, 0),
            _ => Color::Rgb(255, 100, 100),
        }
    }
    pub fn warning() -> Color {
        match Self::current() {
            2 => Color::Rgb(255, 255, 0),
            _ => Color::Rgb(255, 200, 80),
        }
    }

    // Text
    pub fn text() -> Color {
        match Self::current() {
            1 => Color::Rgb(40, 40, 50),
            2 => Color::Rgb(255, 255, 255),
            _ => Color::Rgb(220, 220, 235),
        }
    }
    pub fn text_dim() -> Color {
        match Self::current() {
            1 => Color::Rgb(100, 100, 110),
            2 => Color::Rgb(150, 150, 150),
            _ => Color::Rgb(130, 135, 160),
        }
    }
    pub fn text_bright() -> Color {
        match Self::current() {
            1 => Color::Rgb(10, 10, 20),
            2 => Color::Rgb(255, 255, 255),
            _ => Color::Rgb(255, 255, 255),
        }
    }

    // Language colors
    pub fn rust_color() -> Color { Color::Rgb(255, 120, 50) }
    pub fn python_color() -> Color { Color::Rgb(80, 180, 255) }
    pub fn js_color() -> Color { Color::Rgb(255, 220, 60) }
    pub fn cpp_color() -> Color { Color::Rgb(100, 200, 200) }

    // XP bar
    pub fn xp_bar() -> Color { Color::Rgb(255, 180, 50) }

    // Styles
    pub fn title_style() -> Style {
        Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD)
    }

    pub fn normal_style() -> Style {
        Style::default().fg(Theme::text())
    }

    pub fn dim_style() -> Style {
        Style::default().fg(Theme::text_dim())
    }

    pub fn highlight_style() -> Style {
        let style = Style::default().fg(Theme::text_bright()).bg(Theme::primary_dim());
        if Self::current() == 2 { // High contrast
            style.fg(Color::Black).bg(Theme::primary())
        } else {
            style
        }
    }

    pub fn correct_style() -> Style {
        Style::default().fg(Theme::success()).add_modifier(Modifier::BOLD)
    }

    pub fn wrong_style() -> Style {
        Style::default().fg(Theme::error()).add_modifier(Modifier::BOLD)
    }

    pub fn code_style() -> Style {
        if Self::current() == 1 {
            Style::default().fg(Color::Rgb(30, 40, 80)).bg(Color::Rgb(230, 230, 240))
        } else {
            Style::default().fg(Color::Rgb(180, 200, 255)).bg(Color::Rgb(28, 30, 40))
        }
    }

    pub fn lang_color(lang: &str) -> Color {
        match lang {
            "rust" => Theme::rust_color(),
            "python" => Theme::python_color(),
            "javascript" => Theme::js_color(),
            "cpp" => Theme::cpp_color(),
            _ => Theme::primary(),
        }
    }
}
