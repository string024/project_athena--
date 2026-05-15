/// XP calculation for a single answer.
pub struct ScoreEvent {
    pub xp_earned: i32,
    pub streak_count: u32,
    pub multiplier: f64,
}

pub struct Scorer {
    pub current_streak: u32,
    pub session_xp: i64,
}

impl Scorer {
    pub fn new() -> Self {
        Self { current_streak: 0, session_xp: 0 }
    }

    /// Score a single answer. Returns the XP delta.
    pub fn score(&mut self, correct: bool, used_hint: bool, answer_time_secs: f64, is_mastered: bool) -> ScoreEvent {
        if correct {
            self.current_streak += 1;
            let final_xp;
            let mut multiplier = 1.0;

            if !is_mastered {
                let base_xp: i32 = 100;

                // Speed bonus: up to +50 for answers under 5 seconds
                let speed_bonus = if answer_time_secs < 5.0 {
                    ((5.0 - answer_time_secs) / 5.0 * 50.0) as i32
                } else {
                    0
                };

                // Hint penalty
                let hint_penalty = if used_hint { -50 } else { 0 };

                // Streak multiplier: x1.5 after 5 consecutive correct
                multiplier = if self.current_streak >= 5 { 1.5 } else { 1.0 };

                let raw_xp = base_xp + speed_bonus + hint_penalty;
                final_xp = (raw_xp as f64 * multiplier) as i32;
            } else {
                let hint_penalty = if used_hint { -50 } else { 0 };
                final_xp = hint_penalty;
            }

            self.session_xp += final_xp as i64;

            ScoreEvent {
                xp_earned: final_xp,
                streak_count: self.current_streak,
                multiplier,
            }
        } else {
            self.current_streak = 0;
            ScoreEvent {
                xp_earned: 0,
                streak_count: 0,
                multiplier: 1.0,
            }
        }
    }
}
