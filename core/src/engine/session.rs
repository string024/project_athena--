use crate::model::{Question, Submission, AnswerResult, PlayerProfile};
use crate::engine::evaluator;
use crate::engine::scorer::Scorer;
use std::time::Instant;

/// A single answered question record.
#[derive(Debug, Clone)]
pub struct AnsweredQuestion {
    pub question: Question,
    pub result: AnswerResult,
    pub time_taken_secs: f64,
    pub was_mastered: bool,
}

/// An active game session.
pub struct Session {
    pub language: String,
    pub topic: Option<String>,
    pub questions: Vec<Question>,
    pub mastered_question_ids: std::collections::HashSet<String>,
    pub current_index: usize,
    pub answers: Vec<AnsweredQuestion>,
    pub scorer: Scorer,
    pub question_start: Instant,
    pub session_start: Instant,
    pub used_hint: bool,
}

/// Summary of a completed session.
#[derive(Debug, Clone)]
pub struct SessionSummary {
    pub language: String,
    pub topic: Option<String>,
    pub total_questions: usize,
    pub correct_count: usize,
    pub new_questions: usize,
    pub new_correct: usize,
    pub total_xp: i64,
    pub accuracy: f64,
    pub total_time_secs: f64,
    pub answers: Vec<AnsweredQuestion>,
}

impl Session {
    pub fn new(language: String, topic: Option<String>, questions: Vec<Question>, mastered_question_ids: std::collections::HashSet<String>) -> Self {
        let now = Instant::now();
        Self {
            language,
            topic,
            questions,
            mastered_question_ids,
            current_index: 0,
            answers: Vec::new(),
            scorer: Scorer::new(),
            question_start: now,
            session_start: now,
            used_hint: false,
        }
    }

    pub fn current_question(&self) -> Option<&Question> {
        self.questions.get(self.current_index)
    }

    pub fn is_finished(&self) -> bool {
        self.current_index >= self.questions.len()
    }

    pub fn total_questions(&self) -> usize {
        self.questions.len()
    }

    pub fn use_hint(&mut self) {
        self.used_hint = true;
    }

    /// Submit an answer for the current question.
    pub fn submit_answer(&mut self, submission: Submission) -> AnswerResult {
        let time_taken = self.question_start.elapsed().as_secs_f64();
        let question = self.questions[self.current_index].clone();
        let is_mastered = self.mastered_question_ids.contains(&question.id);

        let (correct, canonical, ordering_user, ordering_correct) = evaluator::evaluate(&question, &submission);
        let score_event = self.scorer.score(correct, self.used_hint, time_taken, is_mastered);

        let result = AnswerResult {
            correct,
            canonical_answer: canonical,
            explanation: question.explanation.clone(),
            xp_earned: score_event.xp_earned,
            ordering_user_lines: ordering_user,
            ordering_correct_lines: ordering_correct,
        };

        self.answers.push(AnsweredQuestion {
            question,
            result: result.clone(),
            time_taken_secs: time_taken,
            was_mastered: is_mastered,
        });

        result
    }

    /// Move to the next question.
    pub fn advance(&mut self) {
        self.current_index += 1;
        self.question_start = Instant::now();
        self.used_hint = false;
    }

    /// Generate a summary of the completed session.
    pub fn summary(&self) -> SessionSummary {
        let correct_count = self.answers.iter().filter(|a| a.result.correct).count();
        let total = self.answers.len();
        
        let new_answers: Vec<_> = self.answers.iter().filter(|a| !a.was_mastered).collect();
        let new_questions = new_answers.len();
        let new_correct = new_answers.iter().filter(|a| a.result.correct).count();

        SessionSummary {
            language: self.language.clone(),
            topic: self.topic.clone(),
            total_questions: total,
            correct_count,
            new_questions,
            new_correct,
            total_xp: self.scorer.session_xp,
            accuracy: if total > 0 { correct_count as f64 / total as f64 * 100.0 } else { 0.0 },
            total_time_secs: self.session_start.elapsed().as_secs_f64(),
            answers: self.answers.clone(),
        }
    }

    /// Apply session results to the player profile.
    pub fn apply_to_profile(&self, profile: &mut PlayerProfile) {
        let summary = self.summary();
        profile.total_xp += summary.total_xp.max(0) as u64;
        profile.total_submissions += summary.new_questions as u64;
        profile.total_correct += summary.new_correct as u64;

        // Update language progress
        profile.ensure_language(&self.language);
        let lang = profile.languages.get_mut(&self.language).unwrap();
        lang.xp += summary.total_xp.max(0) as u64;
        lang.level = (lang.xp / 1000) as u32;

        // Update per-topic progress
        for answered in &self.answers {
            profile.ensure_topic(&self.language, &answered.question.topic);
            let topic = profile.languages.get_mut(&self.language).unwrap()
                .topics.get_mut(&answered.question.topic).unwrap();

            if !topic.seen.contains(&answered.question.id) {
                topic.seen.push(answered.question.id.clone());
            }

            // Update per-question attempt count
            let is_already_solved = topic.solved.contains(&answered.question.id);
            if !is_already_solved {
                let current_attempts = topic.attempts.entry(answered.question.id.clone()).or_insert(0);
                *current_attempts += 1;
            }

            if answered.result.correct {
                if !topic.solved.contains(&answered.question.id) {
                    topic.solved.push(answered.question.id.clone());
                }
                topic.wrong.retain(|id| id != &answered.question.id);
            } else {
                // Only mark as wrong if it has never been solved
                if !topic.solved.contains(&answered.question.id) {
                    if !topic.wrong.contains(&answered.question.id) {
                        topic.wrong.push(answered.question.id.clone());
                    }
                }
            }
        }

        // Update last played date and streak
        let today = chrono::Local::now().date_naive();
        if profile.last_played.is_empty() {
            profile.streak_days = 1;
        } else if let Ok(last_played_date) = chrono::NaiveDate::parse_from_str(&profile.last_played, "%Y-%m-%d") {
            let days_diff = (today - last_played_date).num_days();
            if days_diff == 1 {
                profile.streak_days += 1;
            } else if days_diff > 1 {
                profile.streak_days = 1;
            }
        } else {
            profile.streak_days = 1;
        }
        profile.last_played = today.format("%Y-%m-%d").to_string();
    }
}
