use rand::seq::SliceRandom;
use crate::model::Question;
use crate::store::bank::QuestionBank;

/// Select questions for a session, avoiding recently seen ones.
pub fn select_questions(
    bank: &QuestionBank,
    language: &str,
    topic: Option<&str>,
    count: usize,
    seen_ids: &[String],
) -> Vec<Question> {
    let candidates: Vec<&Question> = bank.filter(language, topic, None);

    // Prioritize unseen questions
    let (unseen, seen): (Vec<_>, Vec<_>) = candidates
        .into_iter()
        .partition(|q| !seen_ids.contains(&q.id));

    let mut selected: Vec<Question> = Vec::new();
    let mut rng = rand::thread_rng();

    // Take from unseen first
    let mut unseen = unseen;
    unseen.shuffle(&mut rng);
    for q in unseen.iter().take(count) {
        selected.push((*q).clone());
    }

    // Fill remaining from seen (spaced repetition: wrong answers come back)
    if selected.len() < count {
        let mut seen = seen;
        seen.shuffle(&mut rng);
        for q in seen.iter().take(count - selected.len()) {
            selected.push((*q).clone());
        }
    }

    // Shuffle final selection
    selected.shuffle(&mut rng);
    selected
}
