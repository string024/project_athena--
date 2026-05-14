use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;
use crate::app::state::MainMenuState;

pub fn render_main_menu(f: &mut Frame, state: &MainMenuState, total_xp: u64, streak: u32) {
    let area = f.area();

    // Clear background
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),  // Header
            Constraint::Length(2),  // Stats bar
            Constraint::Min(10),   // Menu
            Constraint::Length(2), // Footer
        ])
        .margin(2)
        .split(area);

    // Header / Logo
    let logo = vec![
        Line::from(Span::styled("  ⚔️  PROJECT ATHENA (η)  ⚔️", Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(Span::styled("  Master programming through active recall", Theme::dim_style())),
        Line::from(Span::styled("  C++ • JavaScript • Python • Rust", Theme::dim_style())),
    ];
    let header = Paragraph::new(logo)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Theme::surface_bright())));
    f.render_widget(header, chunks[0]);

    // Stats bar
    let stats_text = Line::from(vec![
        Span::styled(format!("  ✨ {} XP", total_xp), Style::default().fg(Theme::xp_bar()).add_modifier(Modifier::BOLD)),
        Span::raw("    "),
        Span::styled(format!("🔥 {} day streak", streak), Style::default().fg(Theme::warning())),
    ]);
    let stats = Paragraph::new(stats_text).alignment(Alignment::Center);
    f.render_widget(stats, chunks[1]);

    // Menu items
    let menu_area = centered_rect(60, 80, chunks[2]);
    let items: Vec<ListItem> = state.items.iter().enumerate().map(|(i, (name, desc))| {
        let style = if i == state.selected {
            Theme::highlight_style()
        } else {
            Theme::normal_style()
        };
        let prefix = if i == state.selected { " ▸ " } else { "   " };
        let content = Line::from(vec![
            Span::styled(format!("{}{}", prefix, name), style.add_modifier(Modifier::BOLD)),
            Span::raw("  "),
            Span::styled(*desc, Theme::dim_style()),
        ]);
        ListItem::new(content)
    }).collect();

    let menu = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Theme::surface_bright()))
            .title(Span::styled(" Menu ", Theme::title_style()))
            .padding(Padding::new(1, 1, 1, 1)));
    f.render_widget(menu, menu_area);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" [j/k] ", Style::default().fg(Theme::primary())),
        Span::styled("Navigate  ", Theme::dim_style()),
        Span::styled(" [Enter] ", Style::default().fg(Theme::primary())),
        Span::styled("Select  ", Theme::dim_style()),
        Span::styled(" [q] ", Style::default().fg(Theme::primary())),
        Span::styled("Quit", Theme::dim_style()),
    ])).alignment(Alignment::Center);
    f.render_widget(footer, chunks[3]);
}

/// Helper to create a centered rect.
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
