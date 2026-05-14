use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::model::AnswerResult;
use crate::ui::theme::Theme;

pub fn render_reveal(f: &mut Frame, area: Rect, result: &AnswerResult) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(if result.correct {
            Style::default().fg(Theme::success())
        } else {
            Style::default().fg(Theme::error())
        })
        .title(Span::styled(
            if result.correct { " ✓ Correct! " } else { " ✗ Wrong " },
            if result.correct { Theme::correct_style() } else { Theme::wrong_style() },
        ));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut lines = vec![];

    // XP
    if result.xp_earned > 0 {
        lines.push(Line::from(Span::styled(
            format!("  +{} XP", result.xp_earned),
            Style::default().fg(Theme::xp_bar()).add_modifier(Modifier::BOLD),
        )));
    }
    lines.push(Line::from(""));

    // Correct answer
    lines.push(Line::from(vec![
        Span::styled("  Answer: ", Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD)),
        Span::styled(&result.canonical_answer, Style::default().fg(Theme::text_bright())),
    ]));
    lines.push(Line::from(""));

    // Explanation
    if !result.explanation.is_empty() {
        lines.push(Line::from(Span::styled("  Explanation:", Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD))));
        for line in result.explanation.lines() {
            lines.push(Line::from(Span::styled(format!("  {}", line), Theme::normal_style())));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("  Press [Enter] to continue...", Theme::dim_style())));

    let para = Paragraph::new(lines).wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}
