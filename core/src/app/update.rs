use crate::app::{App, AppScreen};
use crate::app::state::{DashboardState, TopicSelectionState, WidgetState, widget_for_question, SettingsState};
use crate::engine::session::Session;
use crate::engine::selector;
use crate::input::keybindings::{key_to_action, Action};
use crate::model::*;
use crate::store::profile;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_key(app: &mut App, key: KeyEvent) {
    let action = key_to_action(key.code, key.modifiers);

    // --- Global quit confirmation (two-press) ---
    // Escape always dismisses the confirmation dialog regardless of screen.
    if action == Action::Escape && app.quit_confirm_pending {
        app.quit_confirm_pending = false;
        return;
    }
    // First Q press: show the confirmation overlay.
    // Second Q press (while pending): actually quit.
    if action == Action::Quit {
        if app.quit_confirm_pending {
            app.should_quit = true;
        } else {
            app.quit_confirm_pending = true;
        }
        return;
    }
    // Any other key while overlay is visible: dismiss without quitting.
    if app.quit_confirm_pending {
        app.quit_confirm_pending = false;
        // fall through — still handle the key normally
    }

    match &app.screen {
        AppScreen::Splash => handle_splash_key(app, action),
        AppScreen::MainMenu => handle_menu_key(app, action),
        AppScreen::Dashboard => handle_dashboard_key(app, action),
        AppScreen::TopicSelection => handle_topic_selection_key(app, action, key),
        AppScreen::Playing => handle_playing_key(app, action, key),
        AppScreen::Reveal(_) => handle_reveal_key(app, action),
        AppScreen::Summary(_) => handle_summary_key(app, action),
        AppScreen::Stats => handle_stats_key(app, action),
        AppScreen::Settings => handle_settings_key(app, action),
        AppScreen::ResetWarning => handle_reset_warning_key(app, action, key),
    }
}

fn handle_splash_key(_app: &mut App, _action: Action) {
    // Splash screen is constant and locked; key inputs are ignored.
}

fn handle_menu_key(app: &mut App, action: Action) {
    match action {
        Action::Up => app.menu_state.previous(),
        Action::Down => app.menu_state.next(),
        Action::Enter => {
            match app.menu_state.selected {
                0 => { // Quick Play
                    app.dashboard_state = DashboardState::new(app.bank.available_languages());
                    app.screen = AppScreen::Dashboard;
                }
                1 => { // Stats
                    app.screen = AppScreen::Stats;
                }
                2 => { // Settings
                    app.settings_state = Some(SettingsState::new(
                        app.config.ui.theme.clone(),
                        app.config.session.default_length,
                    ));
                    app.screen = AppScreen::Settings;
                }
                3 => {
                    app.screen = AppScreen::ResetWarning;
                }
                4 => app.should_quit = true, // Quit
                _ => {}
            }
        }
        Action::Quit => app.should_quit = true,
        _ => {}
    }
}

fn handle_dashboard_key(app: &mut App, action: Action) {
    match action {
        Action::Up => app.dashboard_state.previous(),
        Action::Down => app.dashboard_state.next(),
        Action::Enter => {
            if let Some(lang) = app.dashboard_state.selected_language().cloned() {
                let topics = app.bank.topics_for(&lang);
                app.topic_state = Some(TopicSelectionState::new(lang, topics, app.config.session.default_length));
                app.screen = AppScreen::TopicSelection;
            }
        }
        Action::Escape | Action::Quit => {
            app.screen = AppScreen::MainMenu;
        }
        _ => {}
    }
}

fn handle_topic_selection_key(app: &mut App, action: Action, key: KeyEvent) {
    if let Some(state) = &mut app.topic_state {
        if state.search_open {
            match key.code {
                KeyCode::Esc => {
                    state.search_open = false;
                    state.search_query.clear();
                }
                KeyCode::Enter => {
                    let filtered = state.filtered_topics();
                    if !filtered.is_empty() {
                        let selected_idx = state.search_selected_idx.min(filtered.len() - 1);
                        let (real_idx, _) = filtered[selected_idx];
                        state.selected_topic = real_idx;
                        state.search_open = false;
                        
                        // Start session immediately
                        let lang = state.language.clone();
                        let topic = state.selected_topic_name();
                        let count = state.selected_count();
                        start_session(app, lang, topic, count);
                    }
                }
                KeyCode::Up => {
                    let filtered_len = state.filtered_topics().len();
                    if filtered_len > 0 {
                        state.search_selected_idx = if state.search_selected_idx == 0 {
                            filtered_len - 1
                        } else {
                            state.search_selected_idx - 1
                        };
                    }
                }
                KeyCode::Down => {
                    let filtered_len = state.filtered_topics().len();
                    if filtered_len > 0 {
                        state.search_selected_idx = (state.search_selected_idx + 1) % filtered_len;
                    }
                }
                KeyCode::Backspace => {
                    state.search_query.pop();
                    state.search_selected_idx = 0; // reset active match on type change
                }
                KeyCode::Char(c) => {
                    state.search_query.push(c);
                    state.search_selected_idx = 0; // reset active match on type change
                }
                _ => {}
            }
            return;
        }
    }

    match action {
        Action::Up => {
            if let Some(state) = &mut app.topic_state { state.previous_topic(); }
        }
        Action::Down => {
            if let Some(state) = &mut app.topic_state { state.next_topic(); }
        }
        Action::Left => {
            if let Some(state) = &mut app.topic_state { state.previous_count(); }
        }
        Action::Right => {
            if let Some(state) = &mut app.topic_state { state.next_count(); }
        }
        Action::Enter => {
            if let Some(state) = &app.topic_state {
                let lang = state.language.clone();
                let topic = state.selected_topic_name();
                let count = state.selected_count();
                start_session(app, lang, topic, count);
            }
        }
        Action::Escape | Action::Quit => {
            app.screen = AppScreen::Dashboard;
        }
        _ => {
            // If '/' is pressed in normal mode, toggle search modal
            if let KeyCode::Char('/') = key.code {
                if let Some(state) = &mut app.topic_state {
                    state.search_open = true;
                    state.search_query.clear();
                    state.search_selected_idx = 0;
                }
            }
        }
    }
}

fn start_session(app: &mut App, language: String, topic: Option<String>, count: usize) {
    let mut seen: Vec<String> = Vec::new();
    let mut mastered: std::collections::HashSet<String> = std::collections::HashSet::new();

    if let Some(lang_prog) = app.profile.languages.get(&language) {
        for t in lang_prog.topics.values() {
            for id in &t.seen {
                seen.push(id.clone());
                if !t.wrong.contains(id) {
                    mastered.insert(id.clone());
                }
            }
        }
    }

    let questions = selector::select_questions(&app.bank, &language, topic.as_deref(), count, &seen);

    if questions.is_empty() {
        return; // No questions available
    }

    let session = Session::new(language, topic, questions, mastered);
    if let Some(q) = session.current_question() {
        app.widget_state = Some(widget_for_question(q));
    }
    app.session = Some(session);
    app.screen = AppScreen::Playing;
}

fn handle_playing_key(app: &mut App, action: Action, key: KeyEvent) {
    let submitted = match &mut app.widget_state {
        Some(WidgetState::Mcq(state)) => {
            match key.code {
                KeyCode::Char(c) if c >= '1' && c <= '4' => {
                    state.select((c as u8 - b'1') as usize);
                    true
                }
                KeyCode::Char(c) if c >= 'a' && c <= 'd' => {
                    state.select((c as u8 - b'a') as usize);
                    true
                }
                _ => false,
            }
        }
        Some(WidgetState::TextInput(state)) => {
            match key.code {
                KeyCode::Esc => { false }
                KeyCode::Enter => { state.submit(); true }
                KeyCode::Backspace => { state.backspace(); false }
                KeyCode::Left => { state.move_left(); false }
                KeyCode::Right => { state.move_right(); false }
                KeyCode::Char(c) => { state.insert(c); false }
                _ => false,
            }
        }
        Some(WidgetState::CodeEditor(state)) => {
            match key.code {
                KeyCode::Esc => { false }
                KeyCode::Enter => {
                    if key.modifiers.contains(crossterm::event::KeyModifiers::SHIFT) {
                        state.new_line();
                        false
                    } else {
                        state.submit();
                        true
                    }
                }
                KeyCode::Tab => { state.tab(); false }
                KeyCode::Backspace => { state.backspace(); false }
                KeyCode::Left => { state.move_left(); false }
                KeyCode::Right => { state.move_right(); false }
                KeyCode::Char(c) => { state.insert(c); false }
                _ => false,
            }
        }
        Some(WidgetState::BugSpotter(state)) => {
            match action {
                Action::Up => { state.move_up(); false }
                Action::Down => { state.move_down(); false }
                Action::Mark => { state.toggle_mark(); false }
                Action::Enter => { state.submit(); true }
                _ => false,
            }
        }
        Some(WidgetState::Ordering(state)) => {
            match action {
                Action::Up => { state.move_up(); false }
                Action::Down => { state.move_down(); false }
                Action::ShiftUp => { state.shift_up(); false }
                Action::ShiftDown => { state.shift_down(); false }
                Action::Enter => { state.submit(); true }
                _ => false,
            }
        }
        _ => false,
    };

    if action == Action::Hint {
        if let Some(session) = &mut app.session {
            session.use_hint();
        }
        return;
    }

    if action == Action::Escape {
        if let Some(session) = app.session.take() {
            session.apply_to_profile(&mut app.profile);
            let _ = profile::save_profile(&app.profile);
        }
        app.widget_state = None;
        app.screen = AppScreen::MainMenu;
        return;
    }

    if submitted {
        if let Some(session) = &mut app.session {
            let submission = match &app.widget_state {
                Some(WidgetState::Mcq(s)) => {
                    s.selected.map(Submission::SelectedIndex)
                }
                Some(WidgetState::TextInput(s)) => {
                    Some(if session.current_question().map(|q| &q.challenge_type) == Some(&ChallengeType::Output) {
                        Submission::TypedText(s.value().to_string())
                    } else {
                        Submission::TypedText(s.value().to_string())
                    })
                }
                Some(WidgetState::CodeEditor(s)) => {
                    Some(Submission::TypedCode(s.value()))
                }
                Some(WidgetState::BugSpotter(s)) => {
                    Some(Submission::MarkedLines(s.marked_lines()))
                }
                Some(WidgetState::Ordering(s)) => {
                    Some(Submission::LineOrder(s.current_order()))
                }
                _ => None,
            };

            if let Some(sub) = submission {
                let result = session.submit_answer(sub);
                app.screen = AppScreen::Reveal(result);
                app.widget_state = None;
            }
        }
    }
}

fn handle_reveal_key(app: &mut App, action: Action) {
    if action == Action::Enter {
        if let Some(session) = &mut app.session {
            session.advance();
            if session.is_finished() {
                let summary = session.summary();
                session.apply_to_profile(&mut app.profile);
                let _ = profile::save_profile(&app.profile);
                app.session = None;
                app.screen = AppScreen::Summary(summary);
            } else if let Some(q) = session.current_question() {
                app.widget_state = Some(widget_for_question(q));
                app.screen = AppScreen::Playing;
            }
        }
    }
}

fn handle_summary_key(app: &mut App, action: Action) {
    if action == Action::Enter || action == Action::Escape {
        app.screen = AppScreen::MainMenu;
    }
}

fn handle_stats_key(app: &mut App, action: Action) {
    if action == Action::Escape {
        app.screen = AppScreen::MainMenu;
    }
}

fn handle_settings_key(app: &mut App, action: Action) {
    if let Some(state) = &mut app.settings_state {
        match action {
            Action::Up => state.previous_item(),
            Action::Down => state.next_item(),
            Action::Left => state.adjust_left(),
            Action::Right => state.adjust_right(),
            Action::Escape | Action::Enter => {
                // Save settings
                app.config.ui.theme = state.current_theme();
                app.config.session.default_length = state.session_length;
                crate::ui::theme::Theme::set_theme(&app.config.ui.theme);
                let _ = app.config.save();
                
                app.settings_state = None;
                app.screen = AppScreen::MainMenu;
            }
            _ => {}
        }
    }
}

fn handle_reset_warning_key(app: &mut App, action: Action, key: KeyEvent) {
    if action == Action::Escape || key.code == KeyCode::Char('n') || key.code == KeyCode::Char('N') {
        app.screen = AppScreen::MainMenu;
    } else if key.code == KeyCode::Char('y') || key.code == KeyCode::Char('Y') {
        app.profile = PlayerProfile::default();
        let _ = profile::save_profile(&app.profile);
        app.screen = AppScreen::MainMenu;
    }
}
