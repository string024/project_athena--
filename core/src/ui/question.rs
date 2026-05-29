use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::model::ChallengeType;
use crate::engine::session::Session;
use crate::ui::theme::Theme;

/// Render the question screen header (progress, question text, code) inside a centered box.
/// Returns the inner area where the widget should be rendered.
pub fn render_question_header(f: &mut Frame, area: Rect, session: &Session) {
    let question = match session.current_question() {
        Some(q) => q,
        None => return,
    };

    // Calculate dynamic content height
    let has_code = !question.code.is_empty();
    let code_lines = if has_code { question.code.lines().count() } else { 0 };
    let code_height = if has_code { code_lines as u16 + 3 } else { 0 }; // +3 for border + padding

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),              // Counter line
            Constraint::Length(1),              // Spacer
            Constraint::Length(2),              // Question text
            Constraint::Length(if has_code { 1 } else { 0 }),  // Spacer before code
            Constraint::Length(code_height),     // Code block
            Constraint::Length(1),              // Divider
        ])
        .split(area);

    // Counter: "Question 1/7"
    let counter = Paragraph::new(Line::from(vec![
        Span::styled(
            format!("Question {}/{}", session.current_index + 1, session.total_questions()),
            Style::default().fg(Color::Rgb(108, 112, 134)), // #6c7086
        ),
    ]));
    f.render_widget(counter, chunks[0]);

    // Question text
    let q_text = Paragraph::new(Line::from(vec![
        Span::styled("Q: ", Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD)),
        Span::styled(&question.question, Style::default().fg(Color::Rgb(205, 214, 244))),
    ]))
    .wrap(Wrap { trim: true });
    f.render_widget(q_text, chunks[2]);

    // Code block (if present)
    if has_code {
        let code_lines_rendered: Vec<Line> = question.code.lines().enumerate().map(|(i, line)| {
            Line::from(vec![
                Span::styled(format!("  {:>3} │ ", i + 1), Style::default().fg(Color::Rgb(108, 112, 134))),
                Span::styled(line, Theme::code_style()),
            ])
        }).collect();
        let code_block = Paragraph::new(code_lines_rendered)
            .block(Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
                .title(Span::styled(" Code ", Style::default().fg(Color::Rgb(108, 112, 134)))));
        f.render_widget(code_block, chunks[4]);
    }

    // Divider
    let divider_width = area.width.saturating_sub(0) as usize;
    let divider = Paragraph::new(Line::from(Span::styled(
        "─".repeat(divider_width),
        Style::default().fg(Color::Rgb(49, 50, 68)),
    )));
    f.render_widget(divider, chunks[5]);
}

/// Get the appropriate footer hints for a challenge type.
pub fn challenge_footer(ct: &ChallengeType) -> Line<'static> {
    let lavender = Color::Rgb(180, 190, 254); // #b4befe
    let dim = Color::Rgb(108, 112, 134);       // #6c7086

    match ct {
        ChallengeType::Mcq => Line::from(vec![
            Span::styled("[a/b/c/d] ", Style::default().fg(lavender)),
            Span::styled("Select  ", Style::default().fg(dim)),
            Span::styled("[Ctrl+h] ", Style::default().fg(lavender)),
            Span::styled("Hint  ", Style::default().fg(dim)),
            Span::styled("[Esc] ", Style::default().fg(lavender)),
            Span::styled("Quit", Style::default().fg(dim)),
        ]),
        ChallengeType::FillBlank | ChallengeType::Output => Line::from(vec![
            Span::styled("Type answer  ", Style::default().fg(dim)),
            Span::styled("[Enter] ", Style::default().fg(lavender)),
            Span::styled("Submit  ", Style::default().fg(dim)),
            Span::styled("[Ctrl+h] ", Style::default().fg(lavender)),
            Span::styled("Hint  ", Style::default().fg(dim)),
            Span::styled("[Esc] ", Style::default().fg(lavender)),
            Span::styled("Quit", Style::default().fg(dim)),
        ]),
        ChallengeType::CodeCompletion => Line::from(vec![
            Span::styled("Type code  ", Style::default().fg(dim)),
            Span::styled("[Shift+Enter] ", Style::default().fg(lavender)),
            Span::styled("New line  ", Style::default().fg(dim)),
            Span::styled("[Enter] ", Style::default().fg(lavender)),
            Span::styled("Submit  ", Style::default().fg(dim)),
            Span::styled("[Esc] ", Style::default().fg(lavender)),
            Span::styled("Quit", Style::default().fg(dim)),
        ]),
        ChallengeType::BugSpot => Line::from(vec![
            Span::styled("[j/k] ", Style::default().fg(lavender)),
            Span::styled("Navigate  ", Style::default().fg(dim)),
            Span::styled("[Space] ", Style::default().fg(lavender)),
            Span::styled("Mark  ", Style::default().fg(dim)),
            Span::styled("[Enter] ", Style::default().fg(lavender)),
            Span::styled("Submit  ", Style::default().fg(dim)),
            Span::styled("[Esc] ", Style::default().fg(lavender)),
            Span::styled("Quit", Style::default().fg(dim)),
        ]),
        ChallengeType::Ordering => Line::from(vec![
            Span::styled("[j/k] ", Style::default().fg(lavender)),
            Span::styled("Navigate  ", Style::default().fg(dim)),
            Span::styled("[Shift+↑/↓] ", Style::default().fg(lavender)),
            Span::styled("Move  ", Style::default().fg(dim)),
            Span::styled("[Enter] ", Style::default().fg(lavender)),
            Span::styled("Submit  ", Style::default().fg(dim)),
            Span::styled("[Esc] ", Style::default().fg(lavender)),
            Span::styled("Quit", Style::default().fg(dim)),
        ]),
    }
}

/// Legacy compat — still used by hint display in mod.rs
pub fn challenge_hints(ct: &ChallengeType) -> &'static str {
    match ct {
        ChallengeType::Mcq => " [a/b/c/d] or [1-4] Select  [Ctrl+h] Hint  [Esc] Quit ",
        ChallengeType::FillBlank | ChallengeType::Output => " Type answer  [Enter] Submit  [Ctrl+h] Hint  [Esc] Quit ",
        ChallengeType::CodeCompletion => " Type code  [Shift+Enter] New line  [Enter] Submit  [Esc] Quit ",
        ChallengeType::BugSpot => " [j/k] Navigate  [Space] Mark line  [Enter] Submit  [Esc] Quit ",
        ChallengeType::Ordering => " [j/k] Navigate  [Shift+↑/↓] Move  [Enter] Submit  [Esc] Quit ",
    }
}
