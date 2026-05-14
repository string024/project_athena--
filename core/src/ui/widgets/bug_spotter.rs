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
        .border_style(Style::default().fg(Theme::primary()))
        .title(Span::styled(" Find the Bug(s) ", Theme::title_style()));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let lines: Vec<Line> = state.lines.iter().enumerate().map(|(i, line)| {
        let is_cursor = i == state.cursor;
        let is_marked = state.marked[i];
        let marker = if is_marked { "🐛" } else { "  " };
        let num_style = if is_cursor { Style::default().fg(Theme::primary()).add_modifier(Modifier::BOLD) } else { Theme::dim_style() };
        let line_style = if is_cursor {
            if is_marked { Style::default().fg(Theme::error()).bg(Theme::surface_bright()) }
            else { Style::default().fg(Theme::text_bright()).bg(Theme::surface_bright()) }
        } else if is_marked {
            Style::default().fg(Theme::error())
        } else {
            Theme::code_style()
        };

        Line::from(vec![
            Span::styled(format!(" {} ", marker), Style::default()),
            Span::styled(format!("{:>3} │ ", i + 1), num_style),
            Span::styled(line.as_str(), line_style),
        ])
    }).collect();

    let para = Paragraph::new(lines);
    f.render_widget(para, inner);
}
