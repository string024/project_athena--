use ratatui::prelude::*;
use ratatui::widgets::*;

pub struct McqState {
    pub options: Vec<String>,
    pub selected: Option<usize>,
}

impl McqState {
    pub fn new(options: Vec<String>) -> Self {
        Self { options, selected: None }
    }

    /// Select by pressing 1-4 or a-d. Returns true if a valid selection was made.
    pub fn select(&mut self, index: usize) -> bool {
        if index < self.options.len() {
            self.selected = Some(index);
            true
        } else {
            false
        }
    }
}

pub fn render_mcq(f: &mut Frame, area: Rect, state: &McqState) {
    let n = state.options.len();
    if n == 0 { return; }

    // Render as full-width boxes to ensure perfect visual consistency and complete readability
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            state.options.iter().map(|_| Constraint::Length(3)).collect::<Vec<_>>()
        )
        .split(area);

    for (i, opt) in state.options.iter().enumerate() {
        if i >= chunks.len() { break; }
        
        let letter = (b'a' + i as u8) as char;
        let is_selected = state.selected == Some(i);

        let border_style = if is_selected {
            Style::default().fg(Color::Rgb(180, 190, 254)) // Lavender
        } else {
            Style::default().fg(Color::Rgb(49, 50, 68)) // Surface0 (#313244)
        };

        let label_style = if is_selected {
            Style::default()
                .fg(Color::Rgb(30, 30, 46))
                .bg(Color::Rgb(180, 190, 254))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(Color::Rgb(180, 190, 254))
                .add_modifier(Modifier::BOLD)
        };

        let text_style = if is_selected {
            Style::default()
                .fg(Color::Rgb(180, 190, 254))
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(205, 214, 244)) // Subtext (#cdd6f4)
        };

        let content = Line::from(vec![
            Span::styled(format!(" {} ", letter), label_style),
            Span::styled(format!(" {}", opt), text_style),
        ]);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .padding(Padding::vertical(0));

        let paragraph = Paragraph::new(content).block(block);
        f.render_widget(paragraph, chunks[i]);
    }
}
