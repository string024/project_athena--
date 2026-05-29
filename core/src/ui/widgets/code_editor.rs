use ratatui::prelude::*;
use ratatui::widgets::*;
use crate::ui::theme::Theme;

pub struct CodeEditorState {
    pub lines: Vec<String>,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub submitted: bool,
}

impl CodeEditorState {
    pub fn new() -> Self {
        Self { lines: vec![String::new()], cursor_line: 0, cursor_col: 0, submitted: false }
    }

    pub fn insert(&mut self, c: char) {
        self.lines[self.cursor_line].insert(self.cursor_col, c);
        self.cursor_col += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
            self.lines[self.cursor_line].remove(self.cursor_col);
        } else if self.cursor_line > 0 {
            let current_line = self.lines.remove(self.cursor_line);
            self.cursor_line -= 1;
            self.cursor_col = self.lines[self.cursor_line].len();
            self.lines[self.cursor_line].push_str(&current_line);
        }
    }

    pub fn new_line(&mut self) {
        let rest = self.lines[self.cursor_line][self.cursor_col..].to_string();
        self.lines[self.cursor_line].truncate(self.cursor_col);
        self.cursor_line += 1;
        self.lines.insert(self.cursor_line, rest);
        self.cursor_col = 0;
    }

    pub fn tab(&mut self) {
        for _ in 0..4 {
            self.insert(' ');
        }
    }

    pub fn move_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if self.cursor_line > 0 {
            self.cursor_line -= 1;
            self.cursor_col = self.lines[self.cursor_line].len();
        }
    }

    pub fn move_right(&mut self) {
        if self.cursor_col < self.lines[self.cursor_line].len() {
            self.cursor_col += 1;
        } else if self.cursor_line + 1 < self.lines.len() {
            self.cursor_line += 1;
            self.cursor_col = 0;
        }
    }

    pub fn submit(&mut self) {
        self.submitted = true;
    }

    pub fn value(&self) -> String {
        self.lines.join("\n")
    }
}

pub fn render_code_editor(f: &mut Frame, area: Rect, state: &CodeEditorState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
        .title(Span::styled(
            " Code Editor ",
            Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD),
        ));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let lines: Vec<Line> = state.lines.iter().enumerate().map(|(i, line)| {
        let num = Span::styled(
            format!("{:>3} │ ", i + 1),
            Style::default().fg(Color::Rgb(108, 112, 134)),
        );
        if i == state.cursor_line {
            let col = state.cursor_col.min(line.len());
            let (before, after) = line.split_at(col);
            Line::from(vec![
                num,
                Span::styled(before, Style::default().fg(Color::Rgb(205, 214, 244))),
                Span::styled("█", Style::default().fg(Color::Rgb(180, 190, 254))),
                Span::styled(after, Style::default().fg(Color::Rgb(205, 214, 244))),
            ])
        } else {
            Line::from(vec![num, Span::styled(line.as_str(), Theme::code_style())])
        }
    }).collect();

    let para = Paragraph::new(lines);
    f.render_widget(para, inner);
}
