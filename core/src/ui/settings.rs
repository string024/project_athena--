use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;
use crate::app::state::SettingsState;
use rand::seq::SliceRandom;

pub fn render_settings(f: &mut Frame, area: Rect, state: &SettingsState) {
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    // Layout: content area centered, with footer at bottom
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Content area (box will be centered here)
            Constraint::Length(2), // Footer
        ])
        .split(area);

    // Centered box: width 55, height 9 (border 2 + padding 2 + 3 items + divider = 9)
    let box_width = 55u16;
    let box_height = 10u16;
    let settings_area = centered_rect(box_width, box_height, outer[0]);

    let mut items = Vec::new();
    let mut rng = rand::thread_rng();
    let symbols = [" ▸ ", " α ", " η ", " ζ ", " ξ ", " σ ", " ψ "];

    // Theme
    let theme_selected = state.selected == 0;
    let theme_style = if theme_selected { Theme::highlight_style() } else { Theme::normal_style() };
    let theme_prefix = if theme_selected { *symbols.choose(&mut rng).unwrap_or(&" ▸ ") } else { "   " };
    items.push(ListItem::new(Line::from(vec![
        Span::styled(format!("{:<25}", format!("{}Theme", theme_prefix)), theme_style),
        Span::styled(format!("< {:^15} >", state.themes[state.theme_idx]), theme_style),
    ])));

    // Session Length
    let len_selected = state.selected == 1;
    let len_style = if len_selected { Theme::highlight_style() } else { Theme::normal_style() };
    let len_prefix = if len_selected { *symbols.choose(&mut rng).unwrap_or(&" ▸ ") } else { "   " };
    items.push(ListItem::new(Line::from(vec![
        Span::styled(format!("{:<25}", format!("{}Session Length", len_prefix)), len_style),
        Span::styled(format!("< {:^15} >", state.session_length), len_style),
    ])));

    // Divider
    let dim_style = Style::default().fg(Color::Rgb(49, 50, 68)); // #313244
    items.push(ListItem::new(Line::from(
        Span::styled("  ─────────────────────────────────────────────────", dim_style),
    )));

    // Edit Profile (placeholder)
    let profile_selected = state.selected == 2;
    let profile_style = if profile_selected { Theme::highlight_style() } else { Theme::dim_style() };
    let profile_prefix = if profile_selected { *symbols.choose(&mut rng).unwrap_or(&" ▸ ") } else { "   " };
    items.push(ListItem::new(Line::from(vec![
        Span::styled(format!("{}Edit Profile", profile_prefix), profile_style),
        Span::styled("  (coming soon)", Style::default().fg(Color::Rgb(88, 91, 112))), // #585b70
    ])));

    let menu = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
            .title(Span::styled(
                " Settings ",
                Style::default()
                    .fg(Color::Rgb(180, 190, 254)) // #b4befe — lavender
                    .add_modifier(Modifier::BOLD),
            ))
            .padding(Padding::new(2, 2, 1, 1)));
    f.render_widget(menu, settings_area);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[j/k] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Navigate  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[h/l] or [←/→] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Adjust  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[Esc] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Save & Exit", Style::default().fg(Color::Rgb(108, 112, 134))),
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
