use ratatui::style::{Color, Modifier, Style};

/// Color palette for the application.
/// Currently only the "native_theme" is implemented.
/// Additional themes will be added later.
pub struct Theme;

impl Theme {
    pub fn set_theme(_name: &str) {
        // Only native_theme is supported for now.
        // Future themes will be handled here.
    }

    // Backgrounds
    pub fn bg() -> Color {
        Color::Rgb(15, 15, 26) // #0f0f1a
    }
    pub fn surface() -> Color {
        Color::Rgb(30, 32, 44)
    }
    pub fn surface_bright() -> Color {
        Color::Rgb(42, 45, 62)
    }

    // Primary accent (violet-blue)
    pub fn primary() -> Color {
        Color::Rgb(138, 120, 255)
    }
    pub fn primary_dim() -> Color {
        Color::Rgb(90, 78, 170)
    }

    // Success / Error / Warning
    pub fn success() -> Color {
        Color::Rgb(80, 220, 140)
    }
    pub fn error() -> Color {
        Color::Rgb(255, 100, 100)
    }
    pub fn warning() -> Color {
        Color::Rgb(255, 200, 80)
    }

    // Text
    pub fn text() -> Color {
        Color::Rgb(220, 220, 235)
    }
    pub fn text_dim() -> Color {
        Color::Rgb(130, 135, 160)
    }
    pub fn text_bright() -> Color {
        Color::Rgb(255, 255, 255)
    }

    // Language colors
    pub fn rust_color() -> Color { Color::Rgb(255, 120, 50) }
    pub fn python_color() -> Color { Color::Rgb(100, 200, 200) }
    pub fn js_color() -> Color { Color::Rgb(255, 220, 60) }
    pub fn cpp_color() -> Color { Color::Rgb(80, 180, 255) }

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
        Style::default().fg(Theme::text_bright()).bg(Theme::primary_dim())
    }

    pub fn correct_style() -> Style {
        Style::default().fg(Theme::success()).add_modifier(Modifier::BOLD)
    }

    pub fn wrong_style() -> Style {
        Style::default().fg(Theme::error()).add_modifier(Modifier::BOLD)
    }

    pub fn code_style() -> Style {
        Style::default().fg(Color::Rgb(180, 200, 255)).bg(Color::Rgb(28, 30, 40))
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
