use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;
use crate::store::bank::QuestionBank;
use crate::model::PlayerProfile;
use crate::app::state::TopicSelectionState;
use rand::seq::SliceRandom;

pub fn render_topic_selection(f: &mut Frame, state: &TopicSelectionState, bank: &QuestionBank, _profile: &PlayerProfile) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(Theme::bg())), area);

    // Layout: content area centered, with footer at bottom
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),    // Content area (box will be centered here)
            Constraint::Length(2), // Footer
        ])
        .split(area);

    // Dynamic height: fit exactly 15 topics at once plus header spacing (15 + 6 = 21)
    let box_height = 21u16;
    let box_width = 55u16;
    let select_area = centered_rect(box_width, box_height, outer[0]);

    // Build the inner content as a list of lines rendered manually
    let lang_name = bank.language_display_name(&state.language);
    let lang_color = Theme::lang_color(&state.language);

    // ── Construct box content ──────────────────────────────────────
    let mut lines: Vec<Line> = Vec::new();

    // Count selector row
    let count_text = format!("◀  {} Questions  ▶", state.selected_count());
    lines.push(Line::from(vec![
        Span::styled(count_text, Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD)),
    ]));

    // Divider
    lines.push(Line::from(Span::styled(
        "─".repeat(box_width as usize - 6), // account for padding
        Style::default().fg(Color::Rgb(49, 50, 68)),
    )));

    let mut rng = rand::thread_rng();
    let symbols = ["> ", "α ", "η ", "ζ ", "ξ ", "σ ", "ψ "];

    // Compute sliding window viewport of exactly 15 items
    let total_topics = state.topics.len();
    let max_visible = 15;

    let mut start_idx = 0;
    if total_topics > max_visible {
        if state.selected_topic >= max_visible {
            start_idx = state.selected_topic - max_visible + 1;
        }
        if start_idx + max_visible > total_topics {
            start_idx = total_topics - max_visible;
        }
    }
    let end_idx = (start_idx + max_visible).min(total_topics);

    // Topic items inside the visible window
    for i in start_idx..end_idx {
        let topic = &state.topics[i];
        let is_selected = i == state.selected_topic;

        let topic_style = if is_selected {
            Style::default().fg(lang_color).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(205, 214, 244)) // #cdd6f4
        };

        let prefix = if is_selected {
            *symbols.choose(&mut rng).unwrap_or(&"> ")
        } else {
            "  "
        };

        if topic == "All Topics" {
            // Special "All Topics" item with star icon
            let total_q = bank.filter(&state.language, None, None).len();
            lines.push(Line::from(vec![
                Span::styled(prefix, topic_style),
                Span::styled("🌟 ", topic_style),
                Span::styled(format!("{:<28}", "All Topics (Mixed)"), topic_style),
                Span::styled(format!("{:>3} questions", total_q), Theme::dim_style()),
            ]));
        } else {
            // Regular topic
            let q_count = bank.filter(&state.language, Some(topic), None).len();
            let pretty_topic = topic.replace("_", " ");
            lines.push(Line::from(vec![
                Span::styled(prefix, topic_style),
                Span::styled("   ", topic_style), // align with the star icon
                Span::styled(format!("{:<28}", pretty_topic), topic_style),
                Span::styled(format!("{:>3} questions", q_count), Theme::dim_style()),
            ]));
        }
    }

    let content = Paragraph::new(lines)
        .block(Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
            .title(Span::styled(
                format!(" {} ─ Select Topic ", lang_name),
                Style::default().fg(lang_color).add_modifier(Modifier::BOLD),
            ))
            .padding(Padding::new(2, 2, 1, 1)));
    f.render_widget(content, select_area);

    if state.search_open {
        // Draw the search modal overlay on top
        let search_area = centered_rect(48, 10, select_area);
        
        // Clear the search area so the main box underneath doesn't bleed through
        f.render_widget(Clear, search_area);

        let filtered = state.filtered_topics();
        let mut search_lines = Vec::new();
        
        // Input text line
        let query_text = format!(" Query: {}{}", state.search_query, if state.search_query.len() < 30 { "█" } else { "" });
        search_lines.push(Line::from(vec![
            Span::styled(query_text, Style::default().fg(Color::Rgb(205, 214, 244)).add_modifier(Modifier::BOLD)),
        ]));

        // Divider
        search_lines.push(Line::from(Span::styled(
            "─".repeat(44),
            Style::default().fg(Color::Rgb(49, 50, 68)),
        )));

        // Matching items (up to 4 matches)
        let display_limit = 4;
        let active_match_idx = state.search_selected_idx;

        if filtered.is_empty() {
            search_lines.push(Line::from(vec![
                Span::styled("   No topics found...", Style::default().fg(Color::Rgb(166, 173, 200))),
            ]));
        } else {
            for idx in 0..display_limit {
                if idx >= filtered.len() { break; }
                let (_, topic) = &filtered[idx];
                let is_hovered = idx == active_match_idx;

                let match_style = if is_hovered {
                    Style::default().fg(lang_color).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Rgb(205, 214, 244))
                };

                let prefix = if is_hovered {
                    *symbols.choose(&mut rng).unwrap_or(&"> ")
                } else {
                    "  "
                };

                let pretty_name = if topic == "All Topics" {
                    "All Topics (Mixed)".to_string()
                } else {
                    topic.replace("_", " ")
                };

                search_lines.push(Line::from(vec![
                    Span::styled(prefix, match_style),
                    Span::styled(format!("{:<32}", pretty_name), match_style),
                ]));
            }
        }

        let search_block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(lang_color))
            .title(Span::styled(" 🔍 Search Topic ", Style::default().fg(lang_color).add_modifier(Modifier::BOLD)))
            .padding(Padding::new(2, 2, 1, 1));

        let search_paragraph = Paragraph::new(search_lines).block(search_block);
        f.render_widget(search_paragraph, search_area);
    }

    // Footer
    let footer = Paragraph::new(Line::from(vec![
        Span::styled("[j/k] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Topic  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[←/→] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Count  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[/] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Search  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[Enter] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Start  ", Style::default().fg(Color::Rgb(108, 112, 134))),
        Span::styled("[Esc] ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled("Back", Style::default().fg(Color::Rgb(108, 112, 134))),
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
