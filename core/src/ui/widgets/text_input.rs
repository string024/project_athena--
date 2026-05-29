use ratatui::prelude::*;
use ratatui::widgets::*;

pub struct TextInputState {
    pub input: String,
    pub cursor_pos: usize,
    pub submitted: bool,
}

impl TextInputState {
    pub fn new() -> Self {
        Self { input: String::new(), cursor_pos: 0, submitted: false }
    }

    pub fn insert(&mut self, c: char) {
        self.input.insert(self.cursor_pos, c);
        self.cursor_pos += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            self.input.remove(self.cursor_pos);
        }
    }

    pub fn move_left(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }

    pub fn move_right(&mut self) {
        if self.cursor_pos < self.input.len() {
            self.cursor_pos += 1;
        }
    }

    pub fn submit(&mut self) {
        self.submitted = true;
    }

    pub fn value(&self) -> &str {
        &self.input
    }
}

pub fn render_text_input(f: &mut Frame, area: Rect, state: &TextInputState, prompt: &str) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(49, 50, 68))) // #313244
        .title(Span::styled(
            format!(" {} ", prompt),
            Style::default().fg(Color::Rgb(180, 190, 254)).add_modifier(Modifier::BOLD),
        ));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Split text at cursor position so the cursor block renders in the right spot
    let (before, after) = state.input.split_at(state.cursor_pos.min(state.input.len()));
    let para = Paragraph::new(Line::from(vec![
        Span::styled("> ", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled(before, Style::default().fg(Color::Rgb(205, 214, 244))),
        Span::styled("█", Style::default().fg(Color::Rgb(180, 190, 254))),
        Span::styled(after, Style::default().fg(Color::Rgb(205, 214, 244))),
    ]));
    f.render_widget(para, inner);
}
