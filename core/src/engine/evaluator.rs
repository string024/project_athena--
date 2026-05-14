use crate::model::{Question, Submission, Answer, ChallengeType};

/// Evaluate the user's submission against the question's answer key.
/// Returns (correct, canonical_answer_string).
pub fn evaluate(question: &Question, submission: &Submission) -> (bool, String) {
    match (&question.challenge_type, submission) {
        // MCQ: compare selected index to answer index
        (ChallengeType::Mcq, Submission::SelectedIndex(idx)) => {
            if let Answer::Index(correct_idx) = &question.answer {
                let correct = idx == correct_idx;
                let canonical = question.options.get(*correct_idx).cloned()
                    .unwrap_or_else(|| format!("Option {}", correct_idx));
                (correct, canonical)
            } else {
                (false, "Invalid answer format".to_string())
            }
        }

        // Fill in the Blank: string comparison with aliases
        (ChallengeType::FillBlank, Submission::TypedText(text)) => {
            if let Answer::Text(correct) = &question.answer {
                let user = text.trim();
                let matched = string_matches(user, correct, question.case_sensitive)
                    || question.accepted_aliases.iter()
                        .any(|alias| string_matches(user, alias, question.case_sensitive));
                (matched, correct.clone())
            } else {
                (false, "Invalid answer format".to_string())
            }
        }

        // Output Predictor: string comparison with whitespace normalization
        (ChallengeType::Output, Submission::TypedText(text)) => {
            if let Answer::Text(correct) = &question.answer {
                let user = normalize_whitespace(text.trim());
                let expected = normalize_whitespace(correct.trim());
                let matched = user == expected
                    || question.accepted_aliases.iter()
                        .any(|alias| normalize_whitespace(alias.trim()) == user);
                (matched, correct.clone())
            } else {
                (false, "Invalid answer format".to_string())
            }
        }

        // Code Completion: check against accepted_answers
        (ChallengeType::CodeCompletion, Submission::TypedCode(code)) => {
            let user = normalize_whitespace(code.trim());
            let matched = question.accepted_answers.iter()
                .any(|accepted| normalize_whitespace(accepted.trim()) == user);
            let canonical = question.accepted_answers.first()
                .cloned()
                .unwrap_or_else(|| {
                    if let Answer::Text(t) = &question.answer { t.clone() }
                    else { String::new() }
                });
            (matched, canonical)
        }

        // Bug Spotter: compare marked line sets
        (ChallengeType::BugSpot, Submission::MarkedLines(lines)) => {
            if let Answer::Lines(correct_lines) = &question.answer {
                let mut user_sorted = lines.clone();
                user_sorted.sort();
                user_sorted.dedup();
                let mut correct_sorted = correct_lines.clone();
                correct_sorted.sort();
                correct_sorted.dedup();
                let correct = user_sorted == correct_sorted;
                let canonical = format!("Lines: {:?}", correct_sorted);
                (correct, canonical)
            } else {
                (false, "Invalid answer format".to_string())
            }
        }

        // Code Ordering: compare submitted order
        (ChallengeType::Ordering, Submission::LineOrder(order)) => {
            if let Answer::Lines(correct_order) = &question.answer {
                let correct = order == correct_order;
                let canonical = format!("Order: {:?}", correct_order);
                (correct, canonical)
            } else {
                (false, "Invalid answer format".to_string())
            }
        }

        _ => (false, "Mismatched challenge type and submission".to_string()),
    }
}

fn string_matches(user: &str, expected: &str, case_sensitive: bool) -> bool {
    if case_sensitive {
        user == expected
    } else {
        user.to_lowercase() == expected.to_lowercase()
    }
}

fn normalize_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}
