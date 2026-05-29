use crate::model::{Question, ChallengeType};
use crate::ui::widgets::{
    bug_spotter::BugSpotterState, code_editor::CodeEditorState, mcq::McqState,
    ordering::OrderingState, text_input::TextInputState,
};
use rand::seq::SliceRandom;

pub struct MainMenuState {
    pub selected: usize,
    pub items: Vec<(&'static str, &'static str)>,
}

impl MainMenuState {
    pub fn new() -> Self {
        Self {
            selected: 0,
            items: vec![
                ("⚔️  Quick Play", "Pick a language and start quizzing"),
                ("📊 Stats Dashboard", "View your progress and badges"),
                ("⚙️  Settings", "Configure keybindings and themes"),
                ("⚠️  Reset Profile", "Erase all progress and start fresh"),
                ("🚪 Quit", "Exit Project Athena"),
            ],
        }
    }

    pub fn next(&mut self) {
        self.selected = (self.selected + 1) % self.items.len();
    }

    pub fn previous(&mut self) {
        self.selected = if self.selected == 0 { self.items.len() - 1 } else { self.selected - 1 };
    }
}

pub struct DashboardState {
    pub selected: usize,
    pub languages: Vec<String>,
}

impl DashboardState {
    pub fn new(languages: Vec<String>) -> Self {
        Self { selected: 0, languages }
    }

    pub fn next(&mut self) {
        if !self.languages.is_empty() {
            self.selected = (self.selected + 1) % self.languages.len();
        }
    }

    pub fn previous(&mut self) {
        if !self.languages.is_empty() {
            self.selected = if self.selected == 0 { self.languages.len() - 1 } else { self.selected - 1 };
        }
    }

    pub fn selected_language(&self) -> Option<&String> {
        self.languages.get(self.selected)
    }
}

pub struct TopicSelectionState {
    pub language: String,
    pub topics: Vec<String>,
    pub selected_topic: usize,
    pub counts: Vec<usize>,
    pub selected_count_idx: usize,
    pub search_open: bool,
    pub search_query: String,
    pub search_selected_idx: usize,
}

impl TopicSelectionState {
    pub fn new(language: String, mut topics: Vec<String>, default_length: usize) -> Self {
        topics.insert(0, "All Topics".to_string());
        
        let mut counts = vec![5, 10, 20, 50];
        if !counts.contains(&default_length) {
            counts.push(default_length);
            counts.sort_unstable();
        }
        let selected_count_idx = counts.iter().position(|&x| x == default_length).unwrap_or(1);
        
        Self {
            language,
            topics,
            selected_topic: 0,
            counts,
            selected_count_idx,
            search_open: false,
            search_query: String::new(),
            search_selected_idx: 0,
        }
    }

    pub fn filtered_topics(&self) -> Vec<(usize, String)> {
        if self.search_query.is_empty() {
            self.topics.iter().enumerate().map(|(idx, t)| (idx, t.clone())).collect()
        } else {
            let q = self.search_query.to_lowercase();
            self.topics.iter().enumerate()
                .filter(|(_, t)| {
                    if *t == "All Topics" {
                        "all topics (mixed)".contains(&q)
                    } else {
                        t.replace("_", " ").to_lowercase().contains(&q)
                    }
                })
                .map(|(idx, t)| (idx, t.clone()))
                .collect()
        }
    }

    pub fn next_topic(&mut self) {
        if !self.topics.is_empty() {
            self.selected_topic = (self.selected_topic + 1) % self.topics.len();
        }
    }

    pub fn previous_topic(&mut self) {
        if !self.topics.is_empty() {
            self.selected_topic = if self.selected_topic == 0 { self.topics.len() - 1 } else { self.selected_topic - 1 };
        }
    }

    pub fn next_count(&mut self) {
        if !self.counts.is_empty() {
            self.selected_count_idx = (self.selected_count_idx + 1) % self.counts.len();
        }
    }

    pub fn previous_count(&mut self) {
        if !self.counts.is_empty() {
            self.selected_count_idx = if self.selected_count_idx == 0 { self.counts.len() - 1 } else { self.selected_count_idx - 1 };
        }
    }

    pub fn selected_topic_name(&self) -> Option<String> {
        if self.selected_topic == 0 {
            None // "All Topics"
        } else {
            self.topics.get(self.selected_topic).cloned()
        }
    }

    pub fn selected_count(&self) -> usize {
        self.counts[self.selected_count_idx]
    }
}


pub enum WidgetState {
    Mcq(McqState),
    TextInput(TextInputState),
    CodeEditor(CodeEditorState),
    BugSpotter(BugSpotterState),
    Ordering(OrderingState),
}

pub fn widget_for_question(q: &Question) -> WidgetState {
    match &q.challenge_type {
        ChallengeType::Mcq => WidgetState::Mcq(McqState::new(q.options.clone())),
        ChallengeType::FillBlank | ChallengeType::Output => {
            WidgetState::TextInput(TextInputState::new())
        }
        ChallengeType::CodeCompletion => WidgetState::CodeEditor(CodeEditorState::new()),
        ChallengeType::BugSpot => WidgetState::BugSpotter(BugSpotterState::new(&q.code)),
        ChallengeType::Ordering => {
            let lines: Vec<String> = q.code.lines().map(|l| l.to_string()).collect();
            let mut shuffled = lines;
            let mut rng = rand::thread_rng();
            shuffled.shuffle(&mut rng);
            WidgetState::Ordering(OrderingState::new(shuffled))
        }
    }
}

pub struct SettingsState {
    pub selected: usize,
    pub items: Vec<&'static str>,
    pub theme_idx: usize,
    pub themes: Vec<String>,
    pub session_length: usize,
}

impl SettingsState {
    pub fn new(current_theme: String, current_length: usize) -> Self {
        let themes = vec!["native_theme".to_string()];
        let theme_idx = themes.iter().position(|t| t == &current_theme).unwrap_or(0);
        Self {
            selected: 0,
            items: vec!["Theme", "Session Length", "Edit Profile"],
            theme_idx,
            themes,
            session_length: current_length,
        }
    }

    pub fn next_item(&mut self) {
        self.selected = (self.selected + 1) % self.items.len();
    }

    pub fn previous_item(&mut self) {
        self.selected = if self.selected == 0 { self.items.len() - 1 } else { self.selected - 1 };
    }

    pub fn adjust_right(&mut self) {
        match self.selected {
            0 => self.theme_idx = (self.theme_idx + 1) % self.themes.len(),
            1 => if self.session_length < 50 { self.session_length += 5 },
            _ => {} // Edit Profile — no-op for now
        }
    }

    pub fn adjust_left(&mut self) {
        match self.selected {
            0 => self.theme_idx = if self.theme_idx == 0 { self.themes.len() - 1 } else { self.theme_idx - 1 },
            1 => if self.session_length > 5 { self.session_length -= 5 },
            _ => {} // Edit Profile — no-op for now
        }
    }

    pub fn current_theme(&self) -> String {
        self.themes[self.theme_idx].clone()
    }
}
