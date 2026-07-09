use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::model::PlayerProfile;
use crate::ui::theme::Theme;
use crate::store::bank::QuestionBank;

pub fn render_stats(f: &mut Frame, area: Rect, profile: &PlayerProfile, bank: &QuestionBank) {
    // Clear background
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    // Layout: content area centered, with footer at bottom
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Content area
            Constraint::Length(2), // Footer
        ])
        .split(area);

    // Centered dashboard box: width 95, height 19 (10 table rows + spacers + summary + padding/borders)
    let box_width = 95u16;
    let box_height = 19u16;
    let dashboard_area = centered_rect(box_width, box_height, outer[0]);

    // Table elements styling
    let dim_style = Style::default().fg(Color::Rgb(108, 112, 134)); // #6c7086
    let header_style = Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD); // #b4befe

    // Border lines
    let border_top = Line::from(Span::styled("╭──────────────┬─────────┬─────────┬──────────────────────┬────────────────┬────────────╮", dim_style));
    let header_sep = Line::from(Span::styled("│              │         │         │                      │─────────┬──────│            │", dim_style));
    let border_mid = Line::from(Span::styled("├──────────────┼─────────┼─────────┼──────────────────────┼─────────┼──────┼────────────┤", dim_style));
    let border_bot = Line::from(Span::styled("╰──────────────┴─────────┴─────────┴──────────────────────┴─────────┴──────┴────────────╯", dim_style));

    // Header row 1 (merged headers)
    let header = Line::from(vec![
        Span::styled("│", dim_style),
        Span::styled(" Language     ", header_style),
        Span::styled("│", dim_style),
        Span::styled("  Level  ", header_style),
        Span::styled("│", dim_style),
        Span::styled("   XP    ", header_style),
        Span::styled("│", dim_style),
        Span::styled("Unique Topics Attended", header_style),
        Span::styled("│", dim_style),
        Span::styled("   Questions    ", header_style),
        Span::styled("│", dim_style),
        Span::styled("  Accuracy  ", header_style),
        Span::styled("│", dim_style),
    ]);

    // Header row 2 (sub-columns)
    let header_2 = Line::from(vec![
        Span::styled("│", dim_style),
        Span::styled("              ", header_style),
        Span::styled("│", dim_style),
        Span::styled("         ", header_style),
        Span::styled("│", dim_style),
        Span::styled("         ", header_style),
        Span::styled("│", dim_style),
        Span::styled("                      ", header_style),
        Span::styled("│", dim_style),
        Span::styled("Attempted", header_style),
        Span::styled("│", dim_style),
        Span::styled("Solved", header_style),
        Span::styled("│", dim_style),
        Span::styled("            ", header_style),
        Span::styled("│", dim_style),
    ]);

    // Languages configuration to match order and color schemes
    let langs = [
        ("python", "Python", Color::Rgb(166, 227, 161)),       // Green
        ("javascript", "JavaScript", Color::Rgb(249, 226, 175)), // Yellow/Orange
        ("cpp", "C++", Color::Rgb(137, 180, 250)),             // Blue
        ("rust", "Rust", Color::Rgb(243, 139, 168)),           // Red/Pink
    ];

    let mut rows = Vec::new();
    let text_style = Style::default().fg(Color::Rgb(205, 214, 244)); // Topics/Questions text

    let row_spacer = Line::from(vec![
        Span::styled("│", dim_style),
        Span::styled("              ", text_style),
        Span::styled("│", dim_style),
        Span::styled("         ", text_style),
        Span::styled("│", dim_style),
        Span::styled("         ", text_style),
        Span::styled("│", dim_style),
        Span::styled("                      ", text_style),
        Span::styled("│", dim_style),
        Span::styled("         ", text_style),
        Span::styled("│", dim_style),
        Span::styled("      ", text_style),
        Span::styled("│", dim_style),
        Span::styled("            ", text_style),
        Span::styled("│", dim_style),
    ]);

    for (i, (id, display, color)) in langs.iter().enumerate() {
        let prog = profile.languages.get(*id);
        let level = prog.map_or(0, |p| p.level);
        let xp = prog.map_or(0, |p| p.xp);

        let topics_att = prog.map_or(0, |p| {
            p.topics.values().filter(|t| !t.seen.is_empty()).count()
        });

        let (questions_att, questions_sol) = prog.map_or((0, 0), |p| {
            let mut att = 0;
            let mut sol = 0;
            for t_prog in p.topics.values() {
                att += t_prog.attempts.values().sum::<u32>() as u64;
                sol += t_prog.solved.len() as u64;
            }
            (att, sol)
        });

        let accuracy_str = if questions_att > 0 {
            format!("{:.1}%", (questions_sol as f64 / questions_att as f64) * 100.0)
        } else {
            "--".to_string()
        };

        // Align each field to its exact column width
        let lang_str = format!(" {:<13}", display);
        let level_str = format!("{:^9}", level);
        let xp_str = format!("{:^9}", xp);
        let topics_att_str = format!("{:^22}", topics_att);
        let questions_att_str = format!("{:^9}", questions_att);
        let questions_sol_str = format!("{:^6}", questions_sol);
        let accuracy_cell_str = format!("{:^12}", accuracy_str);

        // Styles
        let val_style = Style::default().fg(Color::Rgb(249, 226, 175)); // Level/XP values
        let acc_style = if questions_att > 0 {
            let ratio = questions_sol as f64 / questions_att as f64;
            let color = if ratio >= 0.75 {
                Color::Rgb(166, 227, 161) // Green
            } else if ratio >= 0.50 {
                Color::Rgb(250, 179, 135) // Peach (distinct from Level/XP yellow)
            } else {
                Color::Rgb(243, 139, 168) // Red
            };
            Style::default().fg(color).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(108, 112, 134))
        };

        rows.push(Line::from(vec![
            Span::styled("│", dim_style),
            Span::styled(lang_str, Style::default().fg(*color).add_modifier(Modifier::BOLD)),
            Span::styled("│", dim_style),
            Span::styled(level_str, val_style),
            Span::styled("│", dim_style),
            Span::styled(xp_str, val_style),
            Span::styled("│", dim_style),
            Span::styled(topics_att_str, text_style),
            Span::styled("│", dim_style),
            Span::styled(questions_att_str, text_style),
            Span::styled("│", dim_style),
            Span::styled(questions_sol_str, text_style),
            Span::styled("│", dim_style),
            Span::styled(accuracy_cell_str, acc_style),
            Span::styled("│", dim_style),
        ]));

        if i < langs.len() - 1 {
            rows.push(row_spacer.clone());
        }
    }

    // Build the summary line with proper variable padding
    let total_accuracy = if profile.total_submissions > 0 {
        format!("{:.1}%", (profile.total_correct as f64 / profile.total_submissions as f64) * 100.0)
    } else {
        "0.0%".to_string()
    };
    let streak_str = if profile.streak_days == 1 { "1 DAY".to_string() } else { format!("{} DAYS", profile.streak_days) };

    let total_solved: usize = profile.languages.values()
        .flat_map(|l| l.topics.values())
        .map(|t| t.solved.len())
        .sum();
    let total_questions = bank.questions.len();
    let solved_str = format!("{}/{}   ", total_solved, total_questions);

    let summary_line = Line::from(vec![
        Span::styled("TOTAL XP: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(format!("{}   ", profile.total_xp), Style::default().fg(Color::Rgb(249, 226, 175)).add_modifier(Modifier::BOLD)),
        Span::styled("STREAK: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(format!("{}   ", streak_str), Style::default().fg(Color::Rgb(249, 226, 175)).add_modifier(Modifier::BOLD)),
        Span::styled("TOTAL SOLVED: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(solved_str, Style::default().fg(Color::Rgb(249, 226, 175)).add_modifier(Modifier::BOLD)),
        Span::styled("SUBMISSIONS: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(format!("{}   ", profile.total_submissions), Style::default().fg(Color::Rgb(249, 226, 175)).add_modifier(Modifier::BOLD)),
        Span::styled("ACCURACY: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(total_accuracy, Style::default().fg(Color::Rgb(249, 226, 175)).add_modifier(Modifier::BOLD)),
    ]).alignment(Alignment::Center);

    // Combine lines
    let mut display_lines = vec![
        border_top,
        header,
        header_sep,
        header_2,
        border_mid,
    ];
    display_lines.extend(rows);
    display_lines.push(border_bot);
    display_lines.push(Line::from("")); // Spacer
    display_lines.push(summary_line);

    // Main Box
    let dashboard_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
        .title(Span::styled(
            " Stats Dashboard ",
            Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD),
        ))
        .padding(Padding::new(2, 2, 1, 1));

    let content = Paragraph::new(display_lines);
    f.render_widget(content.block(dashboard_block), dashboard_area);

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[Esc] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Back to Menu", Style::default().fg(Color::Rgb(108, 112, 134))),
    ])).alignment(Alignment::Center);
    f.render_widget(footer, outer[1]);
}

/// Create a centered rect with exact character width and height.
fn centered_rect(width: u16, height: u16, r: Rect) -> Rect {
    let x = r.x + r.width.saturating_sub(width) / 2;
    let y = r.y + r.height.saturating_sub(height) / 2;
    Rect::new(
        x,
        y,
        width.min(r.width),
        height.min(r.height),
    )
}
