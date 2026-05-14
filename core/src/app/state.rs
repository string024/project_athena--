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
                ("📊 Stats & Profile", "View your progress and badges"),
                ("⚙️  Settings", "Configure keybindings and themes"),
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
