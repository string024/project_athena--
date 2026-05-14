use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::model::ChallengeType;
use crate::engine::session::Session;
use crate::ui::theme::Theme;

/// Render the question screen header (progress, question text, code).
pub fn render_question_header(f: &mut Frame, area: Rect, session: &Session) {
    let question = match session.current_question() {
        Some(q) => q,
        None => return,
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),  // Progress bar
            Constraint::Length(3),  // Question text
            Constraint::Min(1),    // Code block (if any)
        ])
        .split(area);

    // Progress
    let progress = format!(
        " Question {}/{} │ {} │ {} │ Difficulty: {}",
        session.current_index + 1,
        session.total_questions(),
        session.language.to_uppercase(),
        question.topic.replace('_', " "),
        match question.difficulty { 1 => "★☆☆", 2 => "★★☆", _ => "★★★" },
    );
    let progress_line = Paragraph::new(Line::from(Span::styled(progress, Theme::dim_style())));
    f.render_widget(progress_line, chunks[0]);

    // Question text
    let q_text = Paragraph::new(Line::from(vec![
        Span::styled("  Q: ", Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD)),
        Span::styled(&question.question, Style::default().fg(Theme::text_bright())),
    ]))
    .wrap(Wrap { trim: true });
    f.render_widget(q_text, chunks[1]);

    // Code block
    if !question.code.is_empty() {
        let code_lines: Vec<Line> = question.code.lines().enumerate().map(|(i, line)| {
            Line::from(vec![
                Span::styled(format!("  {:>3} │ ", i + 1), Theme::dim_style()),
                Span::styled(line, Theme::code_style()),
            ])
        }).collect();
        let code_block = Paragraph::new(code_lines)
            .block(Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Theme::surface_bright()))
                .title(Span::styled(" Code ", Theme::dim_style())));
        f.render_widget(code_block, chunks[2]);
    }
}

/// Get the appropriate footer hints for a challenge type.
pub fn challenge_hints(ct: &ChallengeType) -> &'static str {
    match ct {
        ChallengeType::Mcq => " [a/b/c/d] or [1-4] Select  [Ctrl+h] Hint  [Esc] Quit ",
        ChallengeType::FillBlank | ChallengeType::Output => " Type answer  [Enter] Submit  [Ctrl+h] Hint  [Esc] Quit ",
        ChallengeType::CodeCompletion => " Type code  [Shift+Enter] New line  [Enter] Submit  [Esc] Quit ",
        ChallengeType::BugSpot => " [j/k] Navigate  [Space] Mark line  [Enter] Submit  [Esc] Quit ",
        ChallengeType::Ordering => " [j/k] Navigate  [Shift+↑/↓] Move  [Enter] Submit  [Esc] Quit ",
    }
}
