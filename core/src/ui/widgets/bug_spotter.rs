use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;

pub struct BugSpotterState {
    pub lines: Vec<String>,
    pub cursor: usize,
    pub marked: Vec<bool>,
    pub submitted: bool,
}

impl BugSpotterState {
    pub fn new(code: &str) -> Self {
        let lines: Vec<String> = code.lines().map(|l| l.to_string()).collect();
        let len = lines.len();
        Self { lines, cursor: 0, marked: vec![false; len], submitted: false }
    }

    pub fn move_up(&mut self) { if self.cursor > 0 { self.cursor -= 1; } }
    pub fn move_down(&mut self) { if self.cursor + 1 < self.lines.len() { self.cursor += 1; } }
    pub fn toggle_mark(&mut self) { self.marked[self.cursor] = !self.marked[self.cursor]; }
    pub fn submit(&mut self) { self.submitted = true; }

    pub fn marked_lines(&self) -> Vec<usize> {
        self.marked.iter().enumerate()
            .filter_map(|(i, &m)| if m { Some(i + 1) } else { None }) // 1-indexed
            .collect()
    }
}

pub fn render_bug_spotter(f: &mut Frame, area: Rect, state: &BugSpotterState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
        .title(Span::styled(
            " Find the Bug(s) ",
            Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD),
        ));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Calculate scroll offset to keep cursor visible
    let visible_lines = inner.height as usize;
    let scroll_offset = if state.cursor >= visible_lines {
        state.cursor - visible_lines + 1
    } else {
        0
    };

    let lines: Vec<Line> = state.lines.iter().enumerate().map(|(i, line)| {
        let is_cursor = i == state.cursor;
        let is_marked = state.marked[i];
        let marker = if is_marked { "🐛" } else { "  " };

        let num_style = if is_cursor {
            Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Rgb(108, 112, 134))
        };

        let line_style = if is_cursor {
            if is_marked {
                Style::default().fg(Color::Rgb(243, 139, 168)).bg(Color::Rgb(49, 50, 68)) // #f38ba8 on surface0
            } else {
                Style::default().fg(Color::Rgb(205, 214, 244)).bg(Color::Rgb(49, 50, 68)) // #cdd6f4 on surface0
            }
        } else if is_marked {
            Style::default().fg(Color::Rgb(243, 139, 168)) // #f38ba8
        } else {
            Theme::code_style()
        };

        Line::from(vec![
            Span::styled(format!(" {} ", marker), Style::default()),
            Span::styled(format!("{:>3} │ ", i + 1), num_style),
            Span::styled(line.as_str(), line_style),
        ])
    }).collect();

    let para = Paragraph::new(lines).scroll((scroll_offset as u16, 0));
    f.render_widget(para, inner);
}
