use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::engine::session::SessionSummary;
use crate::ui::theme::Theme;

pub fn render_summary(f: &mut Frame, area: Rect, summary: &SessionSummary) {
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),  // Header
            Constraint::Length(8),  // Stats
            Constraint::Min(4),    // Per-question breakdown
            Constraint::Length(2), // Footer
        ])
        .margin(2)
        .split(area);

    // Header
    let header = Paragraph::new(vec![
        Line::from(Span::styled("  ⚔️  Session Complete!", Theme::title_style())),
        Line::from(""),
        Line::from(Span::styled(
            format!("  {} — {}", summary.language.to_uppercase(),
                summary.topic.as_deref().unwrap_or("All Topics")),
            Theme::dim_style(),
        )),
    ]);
    f.render_widget(header, chunks[0]);

    // Stats
    let accuracy_color = if summary.accuracy >= 80.0 { Theme::success() }
        else if summary.accuracy >= 50.0 { Theme::warning() }
        else { Theme::error() };

    let stats = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  Accuracy:  ", Theme::dim_style()),
            Span::styled(format!("{:.0}%", summary.accuracy), Style::default().fg(accuracy_color).add_modifier(Modifier::BOLD)),
            Span::styled(format!("  ({}/{})", summary.correct_count, summary.total_questions), Theme::dim_style()),
        ]),
        Line::from(vec![
            Span::styled("  XP Earned: ", Theme::dim_style()),
            Span::styled(format!("+{}", summary.total_xp), Style::default().fg(Theme::xp_bar()).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Time:      ", Theme::dim_style()),
            Span::styled(format!("{:.0}s", summary.total_time_secs), Theme::normal_style()),
        ]),
    ])
    .block(Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Theme::surface_bright()))
        .title(Span::styled(" Results ", Theme::title_style())));
    f.render_widget(stats, chunks[1]);

    // Per-question breakdown
    let items: Vec<ListItem> = summary.answers.iter().enumerate().map(|(_i, a)| {
        let icon = if a.result.correct { "✓" } else { "✗" };
        let style = if a.result.correct { Theme::correct_style() } else { Theme::wrong_style() };
        let content = Line::from(vec![
            Span::styled(format!("  {} ", icon), style),
            Span::styled(
                if a.question.question.len() > 60 {
                    format!("{}...", &a.question.question[..57])
                } else {
                    a.question.question.clone()
                },
                Theme::normal_style(),
            ),
            Span::styled(format!("  {:.1}s", a.time_taken_secs), Theme::dim_style()),
        ]);
        ListItem::new(content)
    }).collect();

    let list = List::new(items)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Theme::surface_bright()))
            .title(Span::styled(" Questions ", Theme::dim_style())));
    f.render_widget(list, chunks[2]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" [Enter] ", Style::default().fg(Theme::primary())),
        Span::styled("Back to Menu", Theme::dim_style()),
    ])).alignment(Alignment::Center);
    f.render_widget(footer, chunks[3]);
}
