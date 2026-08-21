use crate::config::AppConfig;
use crate::engine::session::{Session, SessionSummary};
use crate::model::*;
use crate::store::bank::QuestionBank;
use crate::store::profile;
use crate::app::state::{DashboardState, MainMenuState, TopicSelectionState, WidgetState, SettingsState};
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::prelude::*;
use std::time::{Duration, Instant};

pub mod state;
pub mod update;

/// Top-level application states.
pub enum AppScreen {
    Splash,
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
    pub quit_confirm_pending: bool,
    // Splash screen state
    pub splash_progress: f64,
    pub splash_start: Option<Instant>,
}

impl App {
    pub fn new(bank: QuestionBank, config: AppConfig) -> Self {
        crate::ui::theme::Theme::set_theme(&config.ui.theme);
        let profile_data = profile::load_profile().unwrap_or_default();
        let languages = bank.available_languages();
        Self {
            screen: AppScreen::Splash,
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
            quit_confirm_pending: false,
            splash_progress: 0.0,
            splash_start: None,
        }
    }

    pub fn run(&mut self, terminal: &mut ratatui::Terminal<impl Backend>) -> anyhow::Result<()> {
        self.splash_start = Some(Instant::now());
        terminal.draw(|f| self.draw(f))?;

        while !self.should_quit {
            // 16ms poll during splash ≈ 60fps; 200ms elsewhere to save CPU.
            let poll_duration = match self.screen {
                AppScreen::Splash => Duration::from_millis(16),
                AppScreen::MainMenu | AppScreen::TopicSelection | AppScreen::Settings | AppScreen::Dashboard | AppScreen::Playing => Duration::from_millis(50),
                _ => Duration::from_millis(200),
            };

            if event::poll(poll_duration)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press || key.kind == KeyEventKind::Repeat {
                        update::handle_key(self, key);
                    }
                }
            }

            // Compute splash progress from wall-clock time (no jitter)
            if let AppScreen::Splash = &self.screen {
                if let Some(start) = self.splash_start {
                    let total_elapsed = start.elapsed();
                    let total_ms = 1600.0; // 1.6s
                    self.splash_progress = (total_elapsed.as_secs_f64() * 1000.0 / total_ms * 100.0).min(100.0);
                    if self.splash_progress >= 100.0 {
                        self.splash_progress = 100.0;
                        self.screen = AppScreen::MainMenu;
                    }
                }
            }

            terminal.draw(|f| self.draw(f))?;
        }
        let _ = profile::save_profile(&self.profile);
        Ok(())
    }

    fn draw(&self, f: &mut Frame) {
        use crate::ui::*;

        match &self.screen {
            AppScreen::Splash => {
                splash::render_splash(f, self.splash_progress);
            }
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

                    // Outer layout: content area + footer
                    let outer = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([
                            Constraint::Min(0),    // Content (centered box)
                            Constraint::Length(2), // Footer
                        ])
                        .split(area);

                    // Calculate dynamic box size based on question content
                    let question = session.current_question();
                    let is_ordering = question.map_or(false, |q| q.challenge_type == ChallengeType::Ordering);
                    // For Ordering questions, code block is hidden (it reveals the answer)
                    let has_code = question.map_or(false, |q| !q.code.is_empty()) && !is_ordering;
                    let code_lines = question.map_or(0, |q| q.code.lines().count());
                    let code_height: u16 = if has_code { code_lines as u16 + 3 } else { 0 };

                    // Widget height depends on type
                    let widget_height: u16 = match &self.widget_state {
                        Some(WidgetState::Mcq(s)) => s.options.len() as u16 * 3,
                        Some(WidgetState::TextInput(_)) => 4,
                        Some(WidgetState::CodeEditor(s)) => (s.lines.len() as u16).max(3) + 3,
                        Some(WidgetState::BugSpotter(s)) => s.lines.len() as u16 + 3,
                        Some(WidgetState::Ordering(s)) => s.lines.len() as u16 + 3,
                        None => 4,
                    };

                    // Box: border(2) + padding(2) + counter(1) + metadata(3) + spacer(1) + question(2) + spacer_or_0 + code + divider(1) + widget
                    let inner_height = 7 + 2 + (if has_code { 1 } else { 0 }) + code_height + 1 + widget_height;
                    let box_height = inner_height + 4; // +4 for border(2) + padding(2)
                    let box_width = 72u16;

                    // Center the box
                    let cx = outer[0].x + outer[0].width.saturating_sub(box_width) / 2;
                    let cy = outer[0].y + outer[0].height.saturating_sub(box_height) / 2;
                    let box_area = Rect::new(
                        cx, cy,
                        box_width.min(outer[0].width),
                        box_height.min(outer[0].height),
                    );

                    // Language-colored border title
                    let lang_name = self.bank.language_display_name(&session.language);
                    let lang_color = theme::Theme::lang_color(&session.language);
                    let topic_display = session.topic.as_deref().unwrap_or("Mixed").replace('_', " ");

                    let outer_block = ratatui::widgets::Block::default()
                        .borders(ratatui::widgets::Borders::ALL)
                        .border_type(ratatui::widgets::BorderType::Rounded)
                        .border_style(Style::default().fg(Color::Rgb(49, 50, 68)))
                        .title(ratatui::text::Span::styled(
                            format!(" {} ─ {} ", lang_name, topic_display),
                            Style::default().fg(lang_color).add_modifier(Modifier::BOLD),
                        ))
                        .padding(ratatui::widgets::Padding::new(2, 2, 1, 1));

                    let inner_area = outer_block.inner(box_area);
                    f.render_widget(outer_block, box_area);

                    // Split inner area: question header + widget + tags
                    let header_height = 6 + (if has_code { 1 } else { 0 }) + code_height + 1;
                    let inner_chunks = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([
                            Constraint::Length(header_height), // Question header + code + divider
                            Constraint::Min(0),                // Widget
                            Constraint::Length(1),             // Tags row at bottom
                        ])
                        .split(inner_area);

                    question::render_question_header(f, inner_chunks[0], session);

                    if let Some(ws) = &self.widget_state {
                        match ws {
                            WidgetState::Mcq(s) => {
                                crate::ui::widgets::mcq::render_mcq(f, inner_chunks[1], s);
                            }
                            WidgetState::TextInput(s) => {
                                let prompt = match session.current_question().map(|q| &q.challenge_type) {
                                    Some(ChallengeType::FillBlank) => "Your Answer",
                                    Some(ChallengeType::Output) => "Expected Output",
                                    _ => "Your Answer",
                                };
                                crate::ui::widgets::text_input::render_text_input(f, inner_chunks[1], s, prompt);
                            }
                            WidgetState::CodeEditor(s) => {
                                crate::ui::widgets::code_editor::render_code_editor(f, inner_chunks[1], s);
                            }
                            WidgetState::BugSpotter(s) => {
                                crate::ui::widgets::bug_spotter::render_bug_spotter(f, inner_chunks[1], s);
                            }
                            WidgetState::Ordering(s) => {
                                crate::ui::widgets::ordering::render_ordering(f, inner_chunks[1], s);
                            }
                        }
                    }

                    // Render Tags at bottom left of the card
                    if let Some(q) = session.current_question() {
                        let tags_str = if q.tags.is_empty() {
                            String::new()
                        } else {
                            format!("[{}]", q.tags.join(", "))
                        };
                        let tags_line = Line::from(vec![
                            Span::styled(tags_str, Style::default().fg(Color::Rgb(108, 112, 134))), // #6c7086
                        ]);
                        let tags_para = ratatui::widgets::Paragraph::new(tags_line).alignment(Alignment::Left);
                        f.render_widget(tags_para, inner_chunks[2]);
                    }

                    // Footer
                    if let Some(q) = session.current_question() {
                        let footer_line = if session.used_hint {
                            let hint_text = if !q.hint.is_empty() {
                                format!("💡 Hint: {}", q.hint)
                            } else {
                                "💡 No hint available for this question.".to_string()
                            };
                            ratatui::text::Line::from(ratatui::text::Span::styled(
                                hint_text,
                                Style::default().fg(Color::Rgb(249, 226, 175)), // #f9e2af — yellow
                            ))
                        } else {
                            question::challenge_footer(&q.challenge_type)
                        };
                        let footer = ratatui::widgets::Paragraph::new(footer_line)
                            .alignment(Alignment::Center);
                        f.render_widget(footer, outer[1]);
                    }
                }
            }
            AppScreen::Reveal(result) => {
                let area = f.area();
                f.render_widget(
                    ratatui::widgets::Block::default().style(Style::default().bg(theme::Theme::bg())),
                    area,
                );
                // Ordering reveals need more space for two code blocks + explanation
                let is_ordering = result.ordering_correct_lines.is_some();
                let constraints = if is_ordering {
                    [Constraint::Percentage(5), Constraint::Percentage(90), Constraint::Percentage(5)]
                } else {
                    [Constraint::Percentage(20), Constraint::Percentage(60), Constraint::Percentage(20)]
                };
                let inner = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints(constraints)
                    .margin(2)
                    .split(area);
                reveal::render_reveal(f, inner[1], result);
            }
            AppScreen::Summary(summary) => {
                summary::render_summary(f, f.area(), summary);
            }
            AppScreen::Stats => {
                stats::render_stats(f, f.area(), &self.profile, &self.bank);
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

        // Quit confirmation overlay — rendered on top of any screen
        if self.quit_confirm_pending {
            let area = f.area();
            let lavender = Color::Rgb(180, 190, 254);
            let warning  = Color::Rgb(243, 139, 168);
            let dim      = Color::Rgb(108, 112, 134);

            // Step 1: wipe the entire buffer so nothing bleeds through
            f.render_widget(ratatui::widgets::Clear, area);

            // Step 2: fill with a dark semi-opaque background
            f.render_widget(
                ratatui::widgets::Block::default()
                    .style(Style::default().bg(Color::Rgb(10, 10, 18))),
                area,
            );

            // Step 3: center the dialog box
            let v = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Percentage(35),
                    Constraint::Length(9),
                    Constraint::Percentage(35),
                ])
                .split(area);
            let h = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(25),
                    Constraint::Percentage(50),
                    Constraint::Percentage(25),
                ])
                .split(v[1]);

            let dialog_area = h[1];

            let block = ratatui::widgets::Block::default()
                .borders(ratatui::widgets::Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(warning))
                .bg(Color::Rgb(20, 20, 32))
                .title(ratatui::text::Span::styled(
                    " 🚪 Quit Project Athena? ",
                    Style::default().fg(warning).add_modifier(Modifier::BOLD),
                ))
                .title_alignment(Alignment::Center);

            let text = vec![
                Line::from(""),
                Line::from(vec![
                    ratatui::text::Span::styled(
                        "Your progress has been saved.",
                        Style::default().fg(Color::Rgb(205, 214, 244)),
                    ),
                ]),
                Line::from(""),
                Line::from(vec![
                    ratatui::text::Span::raw("Press "),
                    ratatui::text::Span::styled("[q]", Style::default().fg(warning).add_modifier(Modifier::BOLD)),
                    ratatui::text::Span::styled(" again to quit", Style::default().fg(dim)),
                    ratatui::text::Span::raw("   "),
                    ratatui::text::Span::styled("[Esc]", Style::default().fg(lavender).add_modifier(Modifier::BOLD)),
                    ratatui::text::Span::styled(" to stay", Style::default().fg(dim)),
                ]),
            ];

            let para = ratatui::widgets::Paragraph::new(text)
                .block(block)
                .alignment(Alignment::Center)
                .wrap(ratatui::widgets::Wrap { trim: true });

            f.render_widget(para, dialog_area);
        }
    }
}
