use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::model::PlayerProfile;
use crate::ui::theme::Theme;

pub fn render_stats(f: &mut Frame, area: Rect, profile: &PlayerProfile) {
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(8),
            Constraint::Min(6),
            Constraint::Length(2),
        ])
        .margin(2)
        .split(area);

    // Title
    let title = Paragraph::new(Line::from(Span::styled("  📊 Stats & Profile", Theme::title_style())))
        .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Theme::surface_bright())));
    f.render_widget(title, chunks[0]);

    // Overall stats
    let stats = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("  Total XP:     ", Theme::dim_style()),
            Span::styled(format!("{}", profile.total_xp), Style::default().fg(Theme::xp_bar()).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("  Streak:       ", Theme::dim_style()),
            Span::styled(format!("{} days", profile.streak_days), Style::default().fg(Theme::warning())),
        ]),
        Line::from(vec![
            Span::styled("  Answered:     ", Theme::dim_style()),
            Span::styled(format!("{}", profile.total_questions_answered), Theme::normal_style()),
        ]),
        Line::from(vec![
            Span::styled("  Accuracy:     ", Theme::dim_style()),
            Span::styled(
                if profile.total_questions_answered > 0 {
                    format!("{:.1}%", profile.total_correct as f64 / profile.total_questions_answered as f64 * 100.0)
                } else { "N/A".into() },
                Theme::normal_style(),
            ),
        ]),
    ])
    .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Theme::surface_bright()))
        .title(Span::styled(" Overview ", Theme::title_style())));
    f.render_widget(stats, chunks[1]);

    // Per-language breakdown
    let mut lang_lines = vec![];
    for (lang_id, lang_prog) in &profile.languages {
        let color = Theme::lang_color(lang_id);
        lang_lines.push(Line::from(vec![
            Span::styled(format!("  {:<14}", lang_id.to_uppercase()), Style::default().fg(color).add_modifier(Modifier::BOLD)),
            Span::styled(format!("Lv.{:<4}", lang_prog.level), Style::default().fg(Theme::xp_bar())),
            Span::styled(format!("{}xp   ", lang_prog.xp), Theme::dim_style()),
            Span::styled(format!("{} topics", lang_prog.topics.len()), Theme::dim_style()),
        ]));
    }
    if lang_lines.is_empty() {
        lang_lines.push(Line::from(Span::styled("  No progress yet. Start a Quick Play!", Theme::dim_style())));
    }
    let lang_block = Paragraph::new(lang_lines)
        .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Theme::surface_bright()))
            .title(Span::styled(" Languages ", Theme::title_style())));
    f.render_widget(lang_block, chunks[2]);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(" [Esc] ", Style::default().fg(Theme::primary())),
        Span::styled("Back to Menu", Theme::dim_style()),
    ])).alignment(Alignment::Center);
    f.render_widget(footer, chunks[3]);
}
