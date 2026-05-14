use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;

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
    // Render options in a 2x2 grid
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(3)])
        .split(area);

    for (row_idx, row) in rows.iter().enumerate() {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(*row);

        for col_idx in 0..2 {
            let opt_idx = row_idx * 2 + col_idx;
            if opt_idx >= state.options.len() { break; }

            let label = format!(" {}  {}", (b'a' + opt_idx as u8) as char, state.options[opt_idx]);
            let style = match state.selected {
                Some(sel) if sel == opt_idx => Style::default().fg(Theme::text_bright()).bg(Theme::primary()).add_modifier(Modifier::BOLD),
                _ => Style::default().fg(Theme::text()).bg(Theme::surface()),
            };

            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(style);

            let para = Paragraph::new(label).style(style).block(block);
            f.render_widget(para, cols[col_idx]);
        }
    }
}
