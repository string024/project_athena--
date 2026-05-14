use crossterm::event::KeyCode;

/// Maps a KeyCode to a navigation/action intent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Select,
    Mark,
    Quit,
    Escape,
    Hint,
    Flag,
    Char(char),
    Backspace,
    Tab,
    ShiftUp,
    ShiftDown,
    Enter,
    None,
}

pub fn key_to_action(code: KeyCode, modifiers: crossterm::event::KeyModifiers) -> Action {
    use crossterm::event::KeyModifiers;

    let shift = modifiers.contains(KeyModifiers::SHIFT);

    match code {
        KeyCode::Char('q') if !shift => Action::Quit,
        KeyCode::Esc => Action::Escape,
        KeyCode::Up if shift => Action::ShiftUp,
        KeyCode::Down if shift => Action::ShiftDown,
        KeyCode::Up | KeyCode::Char('k') => Action::Up,
        KeyCode::Down | KeyCode::Char('j') => Action::Down,
        KeyCode::Left => Action::Left,
        KeyCode::Right => Action::Right,
        KeyCode::Enter => Action::Enter,
        KeyCode::Char(' ') => Action::Mark,
        KeyCode::Char('h') if modifiers.contains(KeyModifiers::CONTROL) => Action::Hint,
        KeyCode::Char('f') if !shift => Action::Flag,
        KeyCode::Tab => Action::Tab,
        KeyCode::Backspace => Action::Backspace,
        KeyCode::Char(c) => Action::Char(c),
        _ => Action::None,
    }
}
