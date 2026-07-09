use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::model::AnswerResult;
use crate::ui::theme::Theme;

pub fn render_reveal(f: &mut Frame, area: Rect, result: &AnswerResult) {
    let is_ordering = result.ordering_correct_lines.is_some();

    if is_ordering {
        render_ordering_reveal(f, area, result);
    } else {
        render_standard_reveal(f, area, result);
    }
}

/// Standard reveal for MCQ, fill-blank, output, code-completion, bug-spot
fn render_standard_reveal(f: &mut Frame, area: Rect, result: &AnswerResult) {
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

/// Ordering-specific reveal: shows "Your Order" vs "Correct Order" as code blocks
fn render_ordering_reveal(f: &mut Frame, area: Rect, result: &AnswerResult) {
    let correct_lines = result.ordering_correct_lines.as_deref().unwrap_or(&[]);
    let user_lines = result.ordering_user_lines.as_deref().unwrap_or(&[]);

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

    let mut lines: Vec<Line> = vec![];

    // XP
    if result.xp_earned > 0 {
        lines.push(Line::from(Span::styled(
            format!("  +{} XP", result.xp_earned),
            Style::default().fg(Theme::xp_bar()).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
    }

    // --- Your Order (only show when wrong) ---
    if !result.correct {
        lines.push(Line::from(Span::styled(
            "  Your Response:",
            Style::default().fg(Theme::error()).add_modifier(Modifier::BOLD),
        )));
        for (i, line) in user_lines.iter().enumerate() {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("    {:>3} │ ", i + 1),
                    Style::default().fg(Color::Rgb(108, 112, 134)),
                ),
                Span::styled(line.as_str(), Theme::code_style()),
            ]));
        }
        lines.push(Line::from(""));
    }

    // --- Correct Order ---
    lines.push(Line::from(Span::styled(
        "  Correct Order:",
        Style::default().fg(Theme::success()).add_modifier(Modifier::BOLD),
    )));
    for (i, line) in correct_lines.iter().enumerate() {
        lines.push(Line::from(vec![
            Span::styled(
                format!("    {:>3} │ ", i + 1),
                Style::default().fg(Color::Rgb(108, 112, 134)),
            ),
            Span::styled(line.as_str(), Theme::code_style()),
        ]));
    }
    lines.push(Line::from(""));

    // --- Explanation ---
    if !result.explanation.is_empty() {
        lines.push(Line::from(Span::styled(
            "  Explanation:",
            Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD),
        )));
        for line in result.explanation.lines() {
            lines.push(Line::from(Span::styled(format!("  {}", line), Theme::normal_style())));
        }
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled("  Press [Enter] to continue...", Theme::dim_style())));

    let para = Paragraph::new(lines).wrap(Wrap { trim: true });
    f.render_widget(para, inner);
}
