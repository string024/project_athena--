use crate::config::AppConfig;
use crate::engine::session::{Session, SessionSummary};
use crate::model::*;
use crate::store::bank::QuestionBank;
use crate::store::profile;
use crate::app::state::{DashboardState, MainMenuState, TopicSelectionState, WidgetState, SettingsState};
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::prelude::*;
use std::time::Duration;

pub mod state;
pub mod update;

/// Top-level application states.
pub enum AppScreen {
    MainMenu,
    Dashboard,
    TopicSelection,
    Playing,
    Reveal(AnswerResult),
    Summary(SessionSummary),
    Stats,
    Settings,
    ResetWarning,
}

pub struct App {
    pub screen: AppScreen,
    pub profile: PlayerProfile,
    pub bank: QuestionBank,
    pub config: AppConfig,
    pub menu_state: MainMenuState,
    pub dashboard_state: DashboardState,
    pub topic_state: Option<TopicSelectionState>,
    pub settings_state: Option<SettingsState>,
    pub session: Option<Session>,
    pub widget_state: Option<WidgetState>,
    pub should_quit: bool,
}

impl App {
    pub fn new(bank: QuestionBank, config: AppConfig) -> Self {
        crate::ui::theme::Theme::set_theme(&config.ui.theme);
        let profile_data = profile::load_profile().unwrap_or_default();
        let languages = bank.available_languages();
        Self {
            screen: AppScreen::MainMenu,
            profile: profile_data,
            bank,
            config,
            menu_state: MainMenuState::new(),
            dashboard_state: DashboardState::new(languages),
            topic_state: None,
            settings_state: None,
            session: None,
            widget_state: None,
            should_quit: false,
        }
    }

    pub fn run(&mut self, terminal: &mut ratatui::Terminal<impl Backend>) -> anyhow::Result<()> {
        terminal.draw(|f| self.draw(f))?;

        while !self.should_quit {
            if event::poll(Duration::from_millis(500))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat {
                        update::handle_key(self, key);
                        terminal.draw(|f| self.draw(f))?;
                    }
                }
            }
        }
        let _ = profile::save_profile(&self.profile);
        Ok(())
    }

    fn draw(&self, f: &mut Frame) {
        use crate::ui::*;

        match &self.screen {
            AppScreen::MainMenu => {
                menu::render_main_menu(f, &self.menu_state, self.profile.total_xp, self.profile.streak_days);
            }
            AppScreen::Dashboard => {
                dashboard::render_dashboard(f, &self.dashboard_state, &self.bank, &self.profile);
            }
            AppScreen::TopicSelection => {
                if let Some(state) = &self.topic_state {
                    topic::render_topic_selection(f, state, &self.bank, &self.profile);
                }
            }
            AppScreen::Playing => {
                if let Some(session) = &self.session {
                    let area = f.area();
                    f.render_widget(
                        ratatui::widgets::Block::default().style(Style::default().bg(theme::Theme::bg())),
                        area,
                    );

                    let chunks = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([
                            Constraint::Percentage(45), // Question header + code
                            Constraint::Percentage(45), // Input widget
                            Constraint::Length(2),      // Footer
                        ])
                        .margin(1)
                        .split(area);

                    question::render_question_header(f, chunks[0], session);

                    if let Some(ws) = &self.widget_state {
                        match ws {
                            WidgetState::Mcq(s) => {
                                crate::ui::widgets::mcq::render_mcq(f, chunks[1], s);
                            }
                            WidgetState::TextInput(s) => {
                                let prompt = match session.current_question().map(|q| &q.challenge_type) {
                                    Some(ChallengeType::FillBlank) => "Your Answer",
                                    Some(ChallengeType::Output) => "Expected Output",
                                    _ => "Your Answer",
                                };
                                crate::ui::widgets::text_input::render_text_input(f, chunks[1], s, prompt);
                            }
                            WidgetState::CodeEditor(s) => {
                                crate::ui::widgets::code_editor::render_code_editor(f, chunks[1], s);
                            }
                            WidgetState::BugSpotter(s) => {
                                crate::ui::widgets::bug_spotter::render_bug_spotter(f, chunks[1], s);
                            }
                            WidgetState::Ordering(s) => {
                                crate::ui::widgets::ordering::render_ordering(f, chunks[1], s);
                            }
                        }
                    }

                    if let Some(q) = session.current_question() {
                        let footer_text = if session.used_hint {
                            if !q.hint.is_empty() {
                                format!("💡 Hint: {}", q.hint)
                            } else {
                                "💡 No hint available for this question.".to_string()
                            }
                        } else {
                            question::challenge_hints(&q.challenge_type).to_string()
                        };
                        let footer = ratatui::widgets::Paragraph::new(ratatui::text::Line::from(
                            ratatui::text::Span::styled(footer_text, theme::Theme::dim_style()),
                        ))
                        .alignment(Alignment::Center);
                        f.render_widget(footer, chunks[2]);
                    }
                }
            }
            AppScreen::Reveal(result) => {
                let area = f.area();
                f.render_widget(
                    ratatui::widgets::Block::default().style(Style::default().bg(theme::Theme::bg())),
                    area,
                );
                let inner = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Percentage(20), Constraint::Percentage(60), Constraint::Percentage(20)])
                    .margin(2)
                    .split(area);
                reveal::render_reveal(f, inner[1], result);
            }
            AppScreen::Summary(summary) => {
                summary::render_summary(f, f.area(), summary);
            }
            AppScreen::Stats => {
                stats::render_stats(f, f.area(), &self.profile);
            }
            AppScreen::Settings => {
                if let Some(state) = &self.settings_state {
                    settings::render_settings(f, f.area(), state);
                }
            }
            AppScreen::ResetWarning => {
                reset::render_reset_warning(f, f.area());
            }
        }
    }
}
