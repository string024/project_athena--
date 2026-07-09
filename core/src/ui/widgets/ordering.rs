use ratatui::prelude::*;
use ratatui::widgets::*;
use rand::seq::SliceRandom;
use crate::ui::theme::Theme;

pub struct OrderingState {
    pub lines: Vec<(usize, String)>, // (original_index, content)
    pub cursor: usize,
    pub submitted: bool,
}

impl OrderingState {
    /// Takes lines in their CORRECT order, assigns original indices, then shuffles.
    /// This way `current_order()` returning [0, 1, 2, ...] means "restored to correct order".
    pub fn new(lines: Vec<String>) -> Self {
        let mut indexed: Vec<(usize, String)> = lines.into_iter().enumerate().collect();
        indexed.shuffle(&mut rand::thread_rng());
        Self { lines: indexed, cursor: 0, submitted: false }
    }

    pub fn move_up(&mut self) { if self.cursor > 0 { self.cursor -= 1; } }
    pub fn move_down(&mut self) { if self.cursor + 1 < self.lines.len() { self.cursor += 1; } }

    pub fn shift_up(&mut self) {
        if self.cursor > 0 {
            self.lines.swap(self.cursor, self.cursor - 1);
            self.cursor -= 1;
        }
    }

    pub fn shift_down(&mut self) {
        if self.cursor + 1 < self.lines.len() {
            self.lines.swap(self.cursor, self.cursor + 1);
            self.cursor += 1;
        }
    }

    pub fn submit(&mut self) { self.submitted = true; }

    /// Returns the current order as 0-indexed original positions.
    pub fn current_order(&self) -> Vec<usize> {
        self.lines.iter().map(|(idx, _)| *idx).collect()
    }
}

pub fn render_ordering(f: &mut Frame, area: Rect, state: &OrderingState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
        .title(Span::styled(
            " Reorder the Code ",
            Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD),
        ));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let lines: Vec<Line> = state.lines.iter().enumerate().map(|(i, (_, content))| {
        let is_cursor = i == state.cursor;
        let style = if is_cursor {
            Style::default()
                .fg(Color::Rgb(205, 214, 244))  // #cdd6f4
                .bg(Color::Rgb(49, 50, 68))      // surface0
                .add_modifier(Modifier::BOLD)
        } else {
            Theme::code_style()
        };
        let prefix = if is_cursor { " ▸ " } else { "   " };
        let num_style = if is_cursor {
            Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(108, 112, 134))
        };
        Line::from(vec![
            Span::styled(format!("{}{:>3} │ ", prefix, i + 1), num_style),
            Span::styled(content.as_str(), style),
        ])
    }).collect();

    let para = Paragraph::new(lines);
    f.render_widget(para, inner);
}
