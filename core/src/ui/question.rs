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
    // For Ordering questions, code block is hidden (it reveals the answer), so treat as no-code
    let has_code = !question.code.is_empty() && question.challenge_type != ChallengeType::Ordering;
    let code_lines = if has_code { question.code.lines().count() } else { 0 };
    let code_height = if has_code { code_lines as u16 + 3 } else { 0 }; // +3 for border + padding

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),              // 2 lines of dual-column metadata
            Constraint::Length(1),              // Spacer
            Constraint::Length(2),              // Question text
            Constraint::Length(if has_code { 1 } else { 0 }),  // Spacer before code
            Constraint::Length(code_height),     // Code block
            Constraint::Length(1),              // Divider
        ])
        .split(area);

    // Row 1: ID (left) and Difficulty (right)
    let left_1 = format!("ID: {}", question.id);
    let right_1_prefix = "Difficulty: ";
    let right_1_val = match question.difficulty {
        1 => "●○○ Easy",
        2 => "●●○ Medium",
        _ => "●●● Hard",
    };
    let right_1_color = match question.difficulty {
        1 => Color::Rgb(166, 227, 161),   // green
        2 => Color::Rgb(249, 226, 175), // yellow
        _ => Color::Rgb(243, 139, 168),   // red
    };
    let right_1_plain_len = right_1_prefix.len() + 8; // "●○○ Easy" is 8 characters wide
    let padding_1 = " ".repeat((area.width as usize).saturating_sub(left_1.len() + right_1_plain_len));

    let line1 = Line::from(vec![
        Span::styled(left_1, Style::default().fg(Color::Rgb(108, 112, 134))), // #6c7086
        Span::raw(padding_1),
        Span::styled(right_1_prefix, Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled(right_1_val, Style::default().fg(right_1_color)),
    ]);

    // Row 2: Question X/Y (left) and Type (right)
    let left_2 = format!("Question {}/{}", session.current_index + 1, session.total_questions());
    let right_2_prefix = "Type: ";
    let type_str = match question.challenge_type {
        ChallengeType::Mcq => "Multiple Choice",
        ChallengeType::FillBlank => "Fill Blank",
        ChallengeType::CodeCompletion => "Code Completion",
        ChallengeType::Output => "Predict Output",
        ChallengeType::BugSpot => "Bug Spotter",
        ChallengeType::Ordering => "Ordering",
    };
    let right_2_plain_len = right_2_prefix.len() + type_str.len();
    let padding_2 = " ".repeat((area.width as usize).saturating_sub(left_2.len() + right_2_plain_len));

    let line2 = Line::from(vec![
        Span::styled(left_2, Style::default().fg(Color::Rgb(108, 112, 134))), // #6c7086
        Span::raw(padding_2),
        Span::styled(right_2_prefix, Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled(type_str, Style::default().fg(Color::Rgb(137, 180, 250))), // #89b4fa
    ]);

    let metadata_widget = Paragraph::new(vec![line1, line2]);
    f.render_widget(metadata_widget, chunks[0]);

    // Question text
    let q_text = Paragraph::new(Line::from(vec![
        Span::styled("Q: ", Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD)),
        Span::styled(&question.question, Style::default().fg(Color::Rgb(205, 214, 244))),
    ]))
    .wrap(Wrap { trim: true });
    f.render_widget(q_text, chunks[2]);

    // Code block (if present) — skip for Ordering questions since the code IS the answer
    let is_ordering = question.challenge_type == ChallengeType::Ordering;
    if has_code && !is_ordering {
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
            Span::styled("[Ctrl+h] ", Style::default().fg(lavender)),
            Span::styled("Hint  ", Style::default().fg(dim)),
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
            Span::styled("[Ctrl+h] ", Style::default().fg(lavender)),
            Span::styled("Hint  ", Style::default().fg(dim)),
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
            Span::styled("[Ctrl+h] ", Style::default().fg(lavender)),
            Span::styled("Hint  ", Style::default().fg(dim)),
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
        ChallengeType::CodeCompletion => " Type code  [Shift+Enter] New line  [Enter] Submit  [Ctrl+h] Hint  [Esc] Quit ",
        ChallengeType::BugSpot => " [j/k] Navigate  [Space] Mark line  [Enter] Submit  [Ctrl+h] Hint  [Esc] Quit ",
        ChallengeType::Ordering => " [j/k] Navigate  [Shift+↑/↓] Move  [Enter] Submit  [Ctrl+h] Hint  [Esc] Quit ",
    }
}
