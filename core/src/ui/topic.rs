use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;
use crate::store::bank::QuestionBank;
use crate::model::PlayerProfile;
use crate::app::state::TopicSelectionState;

pub fn render_topic_selection(f: &mut Frame, state: &TopicSelectionState, bank: &QuestionBank, _profile: &PlayerProfile) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Title & Count selector
            Constraint::Min(10),    // Topic list
            Constraint::Length(2),  // Footer
        ])
        .margin(2)
        .split(area);

    // Title & Count
    let lang_name = bank.language_display_name(&state.language);
    let count_text = format!("◀ {} Questions ▶", state.selected_count());
    
    let title_line = Line::from(vec![
        Span::styled(format!("  {} - Select Topic  ", lang_name), Theme::title_style()),
        Span::raw(" | "),
        Span::styled(count_text, Style::default().fg(Theme::primary_dim()).add_modifier(Modifier::BOLD)),
    ]);
    let title = Paragraph::new(title_line)
        .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Theme::surface_bright())));
    f.render_widget(title, chunks[0]);

    // Topic list
    let items: Vec<ListItem> = state.topics.iter().enumerate().map(|(i, topic)| {
        let display_name = if topic == "All Topics" {
            "🌟 All Topics (Mixed)".to_string()
        } else {
            // Count questions in this topic
            let q_count = bank.filter(&state.language, Some(topic), None).len();
            format!("{} ({} questions)", topic, q_count)
        };

        let style = if i == state.selected_topic {
            Style::default().fg(Theme::text_bright()).bg(Theme::surface_bright())
        } else {
            Style::default().fg(Theme::text())
        };

        let prefix = if i == state.selected_topic { " ▸ " } else { "   " };
        let content = Line::from(vec![
            Span::styled(format!("{}{}", prefix, display_name), style),
        ]);
        ListItem::new(content)
    }).collect();

    let list = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Theme::surface_bright()))
            .title(Span::styled(" Topics ", Theme::title_style()))
            .padding(Padding::new(1, 1, 1, 1)));
    f.render_widget(list, chunks[1]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" [↑/↓] ", Style::default().fg(Theme::primary())),
        Span::styled("Topic  ", Theme::dim_style()),
        Span::styled(" [←/→] ", Style::default().fg(Theme::primary())),
        Span::styled("Count  ", Theme::dim_style()),
        Span::styled(" [Enter] ", Style::default().fg(Theme::primary())),
        Span::styled("Start  ", Theme::dim_style()),
        Span::styled(" [Esc] ", Style::default().fg(Theme::primary())),
        Span::styled("Back", Theme::dim_style()),
    ])).alignment(Alignment::Center);
    f.render_widget(footer, chunks[2]);
}
