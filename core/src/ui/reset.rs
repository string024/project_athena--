use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;

pub fn render_reset_warning(f: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Theme::error()))
        .bg(Theme::bg())
        .title(" ⚠️  RESET PROFILE ")
        .title_alignment(Alignment::Center);

    let text = vec![
        Line::from(vec![Span::styled("WARNING: This will permanently erase all your progress!", Style::default().fg(Theme::error()).add_modifier(Modifier::BOLD))]),
        Line::from(""),
        Line::from("You will lose all XP, badges, stats, and language levels."),
        Line::from("This action cannot be undone."),
        Line::from(""),
        Line::from(vec![
            Span::raw("Press "),
            Span::styled("'y'", Style::default().fg(Theme::error()).add_modifier(Modifier::BOLD)),
            Span::raw(" to confirm reset, or "),
            Span::styled("'n' / ESC", Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD)),
            Span::raw(" to cancel."),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });

    // Center the warning box
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(30), Constraint::Length(10), Constraint::Percentage(30)])
        .split(area);
        
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(20), Constraint::Percentage(60), Constraint::Percentage(20)])
        .split(vertical[1]);

    f.render_widget(paragraph, horizontal[1]);
}
