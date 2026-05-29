use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;
use crate::app::state::MainMenuState;
use rand::seq::SliceRandom;

/// Menu item display config: (label, color)
/// Matches the Catppuccin Mocha palette from the prototype.
const MENU_COLORS: [(u8, u8, u8); 5] = [
    (137, 180, 250), // #89b4fa — Quick Play (blue)
    (166, 227, 161), // #a6e3a1 — Stats Dashboard (green)
    (250, 179, 135), // #fab387 — Settings (peach)
    (243, 139, 168), // #f38ba8 — Reset Profile (red/pink)
    (108, 112, 134), // #6c7086 — Quit (dim overlay)
];

pub fn render_main_menu(f: &mut Frame, state: &MainMenuState, _total_xp: u64, _streak: u32) {
    let area = f.area();

    // Clear background
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    // Layout: vertically center the menu box, with footer at the bottom
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Content area (box will be centered here)
            Constraint::Length(2), // Footer
        ])
        .split(area);

    // Match Python prototype: width 35, compact height (border 2 + padding 2 + 5 items = 9)
    let box_width = 35u16;
    let box_height = 9u16;
    let menu_area = centered_rect(box_width, box_height, outer[0]);

    // Build menu items with Catppuccin-colored labels and shuffling prefix
    let labels = ["Quick Play", "Stats Dashboard", "Settings", "Reset Profile", "Quit"];
    let mut rng = rand::thread_rng();
    let symbols = ["> ", "α ", "η ", "ζ ", "ξ ", "σ ", "ψ "];

    let items: Vec<ListItem> = labels.iter().enumerate().map(|(i, &label)| {
        let (r, g, b) = MENU_COLORS[i];
        let color = Color::Rgb(r, g, b);
        let is_selected = i == state.selected;

        let line = if is_selected {
            let symbol = *symbols.choose(&mut rng).unwrap_or(&"> ");
            Line::from(vec![
                Span::styled(symbol, Style::default().fg(color).add_modifier(Modifier::BOLD)),
                Span::styled(label, Style::default().fg(color).add_modifier(Modifier::BOLD)),
            ])
        } else {
            Line::from(vec![
                Span::styled("  ", Style::default().fg(color)),
                Span::styled(label, Style::default().fg(color)),
            ])
        };

        ListItem::new(line)
    }).collect();

    // Highlight bar style — subtle surface background on selected row
    let highlight_style = Style::default()
        .bg(Color::Rgb(49, 50, 68)) // #313244 — Catppuccin surface0
        .add_modifier(Modifier::BOLD);

    let menu = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
            .title(Span::styled(
                " Menu ",
                Style::default()
                    .fg(Color::Rgb(180, 190, 254)) // #b4befe — lavender
                    .add_modifier(Modifier::BOLD),
            ))
            .padding(Padding::new(2, 2, 1, 1))) // left, right, top, bottom — match Python's padding: 1 2
        .highlight_style(highlight_style);

    // Use stateful rendering with index
    let mut list_state = ListState::default().with_selected(Some(state.selected));
    f.render_stateful_widget(menu, menu_area, &mut list_state);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[j/k] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Navigate  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[Enter] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Select  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[q] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Quit", Style::default().fg(Color::Rgb(108, 112, 134))),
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
