use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;
use crate::app::state::SettingsState;

pub fn render_settings(f: &mut Frame, area: Rect, state: &SettingsState) {
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(10),
            Constraint::Length(2),
        ])
        .margin(2)
        .split(area);

    let title = Paragraph::new(Line::from(vec![
        Span::styled(" ⚙️  Settings ", Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD)),
    ]))
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Theme::surface_bright())));
    f.render_widget(title, chunks[0]);

    let list_area = centered_rect(60, 60, chunks[1]);
    
    let mut items = Vec::new();
    
    // Theme
    let theme_style = if state.selected == 0 { Theme::highlight_style() } else { Theme::normal_style() };
    let theme_prefix = if state.selected == 0 { " ▸ " } else { "   " };
    items.push(ListItem::new(Line::from(vec![
        Span::styled(format!("{:<30}", format!("{}Theme", theme_prefix)), theme_style),
        Span::styled(format!("< {:^15} >", state.themes[state.theme_idx]), theme_style),
    ])));

    // Session Length
    let len_style = if state.selected == 1 { Theme::highlight_style() } else { Theme::normal_style() };
    let len_prefix = if state.selected == 1 { " ▸ " } else { "   " };
    items.push(ListItem::new(Line::from(vec![
        Span::styled(format!("{:<30}", format!("{}Session Length", len_prefix)), len_style),
        Span::styled(format!("< {:^15} >", state.session_length), len_style),
    ])));

    let menu = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Theme::surface_bright()))
            .title(Span::styled(" Configuration ", Theme::title_style()))
            .padding(Padding::new(1, 1, 1, 1)));
    f.render_widget(menu, list_area);

    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" [j/k] ", Style::default().fg(Theme::primary())),
        Span::styled("Navigate  ", Theme::dim_style()),
        Span::styled(" [h/l] or [←/→] ", Style::default().fg(Theme::primary())),
        Span::styled("Adjust  ", Theme::dim_style()),
        Span::styled(" [Esc] ", Style::default().fg(Theme::primary())),
        Span::styled("Save & Exit", Theme::dim_style()),
    ])).alignment(Alignment::Center);
    f.render_widget(footer, chunks[2]);
}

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
