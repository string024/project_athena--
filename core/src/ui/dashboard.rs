use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;
use crate::store::bank::QuestionBank;
use crate::model::PlayerProfile;
use crate::app::state::DashboardState;
use rand::seq::SliceRandom;

pub fn render_dashboard(f: &mut Frame, state: &DashboardState, bank: &QuestionBank, profile: &PlayerProfile) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    // Layout: content area centered, with footer at bottom
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Content area (box will be centered here)
            Constraint::Length(2), // Footer
        ])
        .split(area);

    // Centered box: width 65 (fits visual columns perfectly + padding), height 8
    let box_width = 65u16;
    let box_height = 8u16;
    let select_area = centered_rect(box_width, box_height, outer[0]);

    let mut rng = rand::thread_rng();
    let symbols = ["> ", "α ", "η ", "ζ ", "ξ ", "σ ", "ψ "];

    // Build language items with Catppuccin-colored labels and shuffling prefix
    let items: Vec<ListItem> = state.languages.iter().enumerate().map(|(i, lang)| {
        let display_name = bank.language_display_name(lang);
        let level = profile.language_level(lang);
        let xp = profile.language_xp(lang);
        let q_count = bank.filter(lang, None, None).len();
        let t_count = bank.topics_for(lang).len();
        let color = Theme::lang_color(lang);

        let is_selected = i == state.selected;

        let style = if is_selected {
            Style::default().fg(color).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(color)
        };

        let prefix = if is_selected {
            *symbols.choose(&mut rng).unwrap_or(&"> ")
        } else {
            "  "
        };

        // Aligning name: target visual width of 16.
        let name_width = visual_width(&display_name);
        let name_padding = if name_width < 16 { " ".repeat(16 - name_width) } else { "".to_string() };
        let formatted_name = format!("{}{}", display_name, name_padding);

        let t_label = if t_count == 1 { "topic" } else { "topics" };

        let content = Line::from(vec![
            Span::styled(prefix, style),
            Span::styled(formatted_name, style),
            Span::styled(format!("Lv.{:<4}", level), Style::default().fg(Theme::xp_bar())),
            Span::styled(format!("{:>4}xp    ", xp), Theme::dim_style()),
            Span::styled(format!("{:>2} {}    ", t_count, t_label), Theme::dim_style()),
            Span::styled(format!("{:>2} questions", q_count), Theme::dim_style()),
        ]);
        ListItem::new(content)
    }).collect();

    // Highlight bar style — subtle surface background on selected row
    let highlight_style = Style::default()
        .bg(Color::Rgb(49, 50, 68)) // #313244 — Catppuccin surface0
        .add_modifier(Modifier::BOLD);

    let list = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
            .title(Span::styled(
                " Select Language ",
                Style::default()
                    .fg(Color::Rgb(180, 190, 254)) // #b4befe — lavender
                    .add_modifier(Modifier::BOLD),
            ))
            .padding(Padding::new(2, 2, 1, 1)))
        .highlight_style(highlight_style);

    // Use stateful rendering with index
    let mut list_state = ListState::default().with_selected(Some(state.selected));
    f.render_stateful_widget(list, select_area, &mut list_state);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[j/k] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Navigate  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[Enter] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Select  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[Esc] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Back", Style::default().fg(Color::Rgb(108, 112, 134))),
    ])).alignment(Alignment::Center);
    f.render_widget(footer, outer[1]);
}

/// Create a centered rect with exact character width and height.
fn centered_rect(width: u16, height: u16, r: Rect) -> Rect {
    let x = r.x + r.width.saturating_sub(width) / 2;
    let y = r.y + r.height.saturating_sub(height) / 2;
    Rect::new(
        x,
        y,
        width.min(r.width),
        height.min(r.height),
    )
}

/// Calculate the visual display width of a string, accounting for U+FE0F
/// (emoji variation selector). When FE0F follows a character that unicode_width
/// considers 1-column (e.g. ⚙ U+2699), the terminal promotes it to emoji
/// presentation at 2 columns. This function detects that and compensates.
fn visual_width(s: &str) -> usize {
    use unicode_width::UnicodeWidthChar;
    let chars: Vec<char> = s.chars().collect();
    let mut width = 0;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\u{fe0f}' {
            // FE0F after a 1-wide char promotes it to 2-wide emoji presentation.
            // We already added 1 for the previous char, so add 1 more.
            if width > 0 {
                width += 1;
            }
            i += 1;
            continue;
        }
        width += c.width().unwrap_or(0);
        i += 1;
    }
    width
}
