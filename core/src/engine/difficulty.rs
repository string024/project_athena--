/// Adaptive difficulty using a simplified ELO-like system.
/// Adjusts per-topic skill score based on answer correctness.
pub fn update_skill(current_skill: f64, correct: bool, question_difficulty: u8) -> f64 {
    let difficulty_rating = match question_difficulty {
        1 => 30.0,
        2 => 55.0,
        3 => 80.0,
        _ => 50.0,
    };

    let expected = 1.0 / (1.0 + 10f64.powf((difficulty_rating - current_skill) / 40.0));
    let actual = if correct { 1.0 } else { 0.0 };
    let k = 16.0; // Learning rate

    let new_skill = current_skill + k * (actual - expected);
    new_skill.clamp(0.0, 100.0)
}

/// Determine the difficulty tier to serve based on current skill.
pub fn recommended_difficulty(skill: f64) -> u8 {
    if skill < 35.0 {
        1 // Beginner
    } else if skill < 70.0 {
        2 // Intermediate
    } else {
        3 // Advanced
    }
}
