use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::model::PlayerProfile;
use crate::ui::theme::Theme;

pub fn render_stats(f: &mut Frame, area: Rect, profile: &PlayerProfile) {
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

    // Centered dashboard box: width 85, height 14 (8 table rows + spacer + summary + padding/borders)
    let box_width = 85u16;
    let box_height = 14u16;
    let dashboard_area = centered_rect(box_width, box_height, outer[0]);

    // Table elements styling
    let dim_style = Style::default().fg(Color::Rgb(108, 112, 134)); // #6c7086
    let header_style = Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD); // #b4befe

    // Border lines
    let border_top = Line::from(Span::styled("╭──────────────┬─────────┬─────────┬───────────────┬─────────────┬────────────╮", dim_style));
    let border_mid = Line::from(Span::styled("├──────────────┼─────────┼─────────┼───────────────┼─────────────┼────────────┤", dim_style));
    let border_bot = Line::from(Span::styled("╰──────────────┴─────────┴─────────┴───────────────┴─────────────┴────────────╯", dim_style));

    // Header row
    let header = Line::from(vec![
        Span::styled("│", dim_style),
        Span::styled(" Language     ", header_style),
        Span::styled("│", dim_style),
        Span::styled("  Level  ", header_style),
        Span::styled("│", dim_style),
        Span::styled("   XP    ", header_style),
        Span::styled("│", dim_style),
        Span::styled(" Unique Topics ", header_style),
        Span::styled("│", dim_style),
        Span::styled("  Questions  ", header_style),
        Span::styled("│", dim_style),
        Span::styled("  Accuracy  ", header_style),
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
    for (id, display, color) in langs {
        let prog = profile.languages.get(id);
        let level = prog.map_or(0, |p| p.level);
        let xp = prog.map_or(0, |p| p.xp);
        let unique_topics = prog.map_or(0, |p| p.topics.len());

        let (seen, wrong) = prog.map_or((0, 0), |p| {
            let mut s = 0;
            let mut w = 0;
            for t_prog in p.topics.values() {
                s += t_prog.seen.len();
                w += t_prog.wrong.len();
            }
            (s, w)
        });

        let correct = seen.saturating_sub(wrong);
        let accuracy_str = if seen > 0 {
            format!("{:.1}%", (correct as f64 / seen as f64) * 100.0)
        } else {
            "--".to_string()
        };

        // Align each field to its exact column width
        let lang_str = format!(" {:<13}", display);
        let level_str = format!("{:^9}", level);
        let xp_str = format!("{:^9}", xp);
        let topics_str = format!("{:^15}", unique_topics);
        let questions_str = format!("{:^13}", seen);
        let accuracy_cell_str = format!("{:^12}", accuracy_str);

        // Styles
        let val_style = Style::default().fg(Color::Rgb(249, 226, 175)); // Level/XP values
        let text_style = Style::default().fg(Color::Rgb(205, 214, 244)); // Topics/Questions text
        let acc_style = if seen > 0 {
            Style::default().fg(Color::Rgb(166, 227, 161)).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(108, 112, 134))
        };

        rows.push(Line::from(vec![
            Span::styled("│", dim_style),
            Span::styled(lang_str, Style::default().fg(color).add_modifier(Modifier::BOLD)),
            Span::styled("│", dim_style),
            Span::styled(level_str, val_style),
            Span::styled("│", dim_style),
            Span::styled(xp_str, val_style),
            Span::styled("│", dim_style),
            Span::styled(topics_str, text_style),
            Span::styled("│", dim_style),
            Span::styled(questions_str, text_style),
            Span::styled("│", dim_style),
            Span::styled(accuracy_cell_str, acc_style),
            Span::styled("│", dim_style),
        ]));
    }

    // Build the summary line with proper variable padding
    let total_accuracy = if profile.total_questions_answered > 0 {
        format!("{:.1}%", (profile.total_correct as f64 / profile.total_questions_answered as f64) * 100.0)
    } else {
        "0.0%".to_string()
    };
    let streak_str = if profile.streak_days == 1 { "1 DAY".to_string() } else { format!("{} DAYS", profile.streak_days) };

    let summary_line = Line::from(vec![
        Span::styled("TOTAL XP: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(format!("{}    ", profile.total_xp), Style::default().fg(Color::Rgb(249, 226, 175)).add_modifier(Modifier::BOLD)),
        Span::styled("STREAK: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(format!("{}    ", streak_str), Style::default().fg(Color::Rgb(249, 226, 175)).add_modifier(Modifier::BOLD)),
        Span::styled("ANSWERED: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(format!("{}    ", profile.total_questions_answered), Style::default().fg(Color::Rgb(205, 214, 244)).add_modifier(Modifier::BOLD)),
        Span::styled("ACCURACY: ", Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled(total_accuracy, Style::default().fg(Color::Rgb(166, 227, 161)).add_modifier(Modifier::BOLD)),
    ]).alignment(Alignment::Center);

    // Combine lines
    let mut display_lines = vec![
        border_top,
        header,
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
