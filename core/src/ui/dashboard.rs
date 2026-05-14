use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;
use crate::store::bank::QuestionBank;
use crate::model::PlayerProfile;
use crate::app::state::DashboardState;

pub fn render_dashboard(f: &mut Frame, state: &DashboardState, bank: &QuestionBank, profile: &PlayerProfile) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Title
            Constraint::Min(10),   // Language cards
            Constraint::Length(2), // Footer
        ])
        .margin(2)
        .split(area);

    // Title
    let title = Paragraph::new(Line::from(vec![
        Span::styled("  ⚔️  ", Style::default()),
        Span::styled("Choose Your Language", Theme::title_style()),
    ]))
    .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Theme::surface_bright())));
    f.render_widget(title, chunks[0]);

    // Language cards
    let items: Vec<ListItem> = state.languages.iter().enumerate().map(|(i, lang)| {
        let display_name = bank.language_display_name(lang);
        let level = profile.language_level(lang);
        let xp = profile.language_xp(lang);
        let q_count = bank.filter(lang, None, None).len();
        let color = Theme::lang_color(lang);

        let style = if i == state.selected {
            Style::default().fg(Theme::text_bright()).bg(Theme::surface_bright())
        } else {
            Style::default().fg(color)
        };

        let prefix = if i == state.selected { " ▸ " } else { "   " };
        let content = Line::from(vec![
            Span::styled(format!("{}{:<25}", prefix, display_name), style.add_modifier(Modifier::BOLD)),
            Span::styled(format!("Lv.{:<4}", level), Style::default().fg(Theme::xp_bar())),
            Span::styled(format!("{}xp   ", xp), Theme::dim_style()),
            Span::styled(format!("{} questions", q_count), Theme::dim_style()),
        ]);
        ListItem::new(content)
    }).collect();

    let list = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Theme::surface_bright()))
            .title(Span::styled(" Languages ", Theme::title_style()))
            .padding(Padding::new(1, 1, 1, 1)));
    f.render_widget(list, chunks[1]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" [j/k] ", Style::default().fg(Theme::primary())),
        Span::styled("Navigate  ", Theme::dim_style()),
        Span::styled(" [Enter] ", Style::default().fg(Theme::primary())),
        Span::styled("Start  ", Theme::dim_style()),
        Span::styled(" [Esc] ", Style::default().fg(Theme::primary())),
        Span::styled("Back", Theme::dim_style()),
    ])).alignment(Alignment::Center);
    f.render_widget(footer, chunks[2]);
}
