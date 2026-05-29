use ratatui::prelude::*;
use ratatui::widgets::{Block, Paragraph};
use rand::Rng;

use crate::ui::theme::Theme;

/// Width of the progress bar in characters.
const BAR_WIDTH: usize = 40;

/// Renders the splash screen with decryption title animation and neon progress bar.
pub fn render_splash(f: &mut Frame, progress: f64) {
    let area = f.area();

    // Clear background
    f.render_widget(
        Block::default().style(Style::default().bg(Theme::bg())),
        area,
    );

    // Vertically center the content — bias slightly past midpoint (55%)
    // to match the prototype's visual centering.
    let content_height = 4u16; // title + subtitle + spacer + bar
    let v_pad = (area.height.saturating_sub(content_height)) * 55 / 100;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(v_pad),    // Top padding
            Constraint::Length(1),        // Title
            Constraint::Length(1),        // Subtitle
            Constraint::Length(1),        // Spacer
            Constraint::Length(1),        // Progress bar
            Constraint::Min(0),          // Bottom padding
        ])
        .split(area);

    // --- Decryption Title ---
    let title_spans = render_shuffled_title(progress);
    let title = Paragraph::new(Line::from(title_spans)).alignment(Alignment::Center);
    f.render_widget(title, chunks[1]);

    // --- Subtitle ---
    let subtitle = Paragraph::new(Line::from(Span::styled(
        "C++ • JavaScript • Python • Rust",
        Style::default().fg(Theme::text_dim()),
    )))
    .alignment(Alignment::Center);
    f.render_widget(subtitle, chunks[2]);

    // --- Neon Glow Progress Bar ---
    let bar_spans = render_neon_bar(progress);
    let bar = Paragraph::new(Line::from(bar_spans)).alignment(Alignment::Center);
    f.render_widget(bar, chunks[4]);
}

/// Renders the decryption title: Greek chars morph into `./project_athena(η)`
/// Text locks in fully at 50% progress (~0.8s of a 1.6s bar).
fn render_shuffled_title(progress: f64) -> Vec<Span<'static>> {
    let target = "./project_athena(η)";
    let target_chars: Vec<char> = target.chars().collect();
    let greek_base: Vec<char> = "πρότζεκτ αθηνα (η) ".chars().collect();
    let greek_pool: &[char] = &['π', 'ρ', 'ό', 'τ', 'ζ', 'ε', 'κ', 'τ', 'α', 'θ', 'η', 'ν', 'α'];

    // Decryption completes at 50% bar progress
    let scaled = (progress / 50.0 * 100.0).min(100.0);
    let locked_count = ((scaled / 100.0) * target_chars.len() as f64) as usize;

    let mut rng = rand::thread_rng();
    let mut spans = Vec::with_capacity(target_chars.len());

    for (i, &tc) in target_chars.iter().enumerate() {
        if i < locked_count {
            // Decrypted: bright lavender
            spans.push(Span::styled(
                tc.to_string(),
                Style::default()
                    .fg(Color::Rgb(205, 214, 244)) // #cdd6f4
                    .add_modifier(Modifier::BOLD),
            ));
        } else {
            // Still shuffling: Greek char
            let ch = if progress == 0.0 {
                greek_base.get(i).copied().unwrap_or(' ')
            } else {
                let base = greek_base.get(i).copied().unwrap_or(' ');
                if rng.gen_bool(0.5) {
                    base
                } else {
                    greek_pool[rng.gen_range(0..greek_pool.len())]
                }
            };
            spans.push(Span::styled(
                ch.to_string(),
                Style::default().fg(Color::Rgb(137, 180, 250)), // #89b4fa
            ));
        }
    }

    spans
}

/// Renders a neon-glow progress bar with a gradient leading edge.
///
/// Body (#7aa2f7) → Transition (#89b4fa) → Brighter (#a9c8ff) →
/// Near-white (#c0d8ff) → Bold tip (#e0eeff) → Glow bleed into empty.
fn render_neon_bar(progress: f64) -> Vec<Span<'static>> {
    let filled = (BAR_WIDTH as f64 * progress / 100.0) as usize;
    let empty = BAR_WIDTH.saturating_sub(filled);
    let bar_char = "━";

    // If nothing filled, all dim
    if filled == 0 {
        return vec![Span::styled(
            bar_char.repeat(BAR_WIDTH),
            Style::default().fg(Color::Rgb(69, 71, 90)), // #45475a
        )];
    }

    let mut spans: Vec<Span<'static>> = Vec::new();

    // Tip gradient colors
    let tip_colors: [(u8, u8, u8); 4] = [
        (137, 180, 250), // #89b4fa — transition
        (169, 200, 255), // #a9c8ff — brighter
        (192, 216, 255), // #c0d8ff — near-white
        (224, 238, 255), // #e0eeff — bright tip
    ];

    if filled >= 4 {
        // Body
        let body_len = filled - 4;
        if body_len > 0 {
            spans.push(Span::styled(
                bar_char.repeat(body_len),
                Style::default().fg(Color::Rgb(122, 162, 247)), // #7aa2f7
            ));
        }
        // 4-char gradient tip
        for (idx, &(r, g, b)) in tip_colors.iter().enumerate() {
            let style = if idx == 3 {
                Style::default().fg(Color::Rgb(r, g, b)).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Rgb(r, g, b))
            };
            spans.push(Span::styled(bar_char.to_string(), style));
        }
    } else {
        // Less than 4 filled: use the tail of the gradient
        let start = 4 - filled;
        for i in 0..filled {
            let (r, g, b) = tip_colors[start + i];
            let style = if i == filled - 1 {
                Style::default().fg(Color::Rgb(r, g, b)).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Rgb(r, g, b))
            };
            spans.push(Span::styled(bar_char.to_string(), style));
        }
    }

    // Glow bleed into the empty section
    if empty >= 2 {
        spans.push(Span::styled(
            bar_char.to_string(),
            Style::default().fg(Color::Rgb(90, 96, 130)), // #5a6082
        ));
        spans.push(Span::styled(
            bar_char.to_string(),
            Style::default().fg(Color::Rgb(69, 74, 100)), // #454a64
        ));
        if empty > 2 {
            spans.push(Span::styled(
                bar_char.repeat(empty - 2),
                Style::default().fg(Color::Rgb(69, 71, 90)), // #45475a
            ));
        }
    } else if empty == 1 {
        spans.push(Span::styled(
            bar_char.to_string(),
            Style::default().fg(Color::Rgb(90, 96, 130)),
        ));
    }
    // empty == 0: no trailing chars

    spans
}
