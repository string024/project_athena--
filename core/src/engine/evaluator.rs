use crate::model::{Question, Submission, Answer, ChallengeType};

/// Evaluate the user's submission against the question's answer key.
/// Returns (correct, canonical_answer_string, ordering_user_lines, ordering_correct_lines).
pub fn evaluate(question: &Question, submission: &Submission) -> (bool, String, Option<Vec<String>>, Option<Vec<String>>) {
    match (&question.challenge_type, submission) {
        // MCQ: compare selected index to answer index
        (ChallengeType::Mcq, Submission::SelectedIndex(idx)) => {
            if let Answer::Index(correct_idx) = &question.answer {
                let correct = idx == correct_idx;
                let canonical = question.options.get(*correct_idx).cloned()
                    .unwrap_or_else(|| format!("Option {}", correct_idx));
                (correct, canonical, None, None)
            } else {
                (false, "Invalid answer format".to_string(), None, None)
            }
        }

        // Fill in the Blank: string comparison with aliases
        (ChallengeType::FillBlank, Submission::TypedText(text)) => {
            if let Answer::Text(correct) = &question.answer {
                let user = text.trim();
                let matched = string_matches(user, correct, question.case_sensitive)
                    || question.accepted_aliases.iter()
                        .any(|alias| string_matches(user, alias, question.case_sensitive));
                (matched, correct.clone(), None, None)
            } else {
                (false, "Invalid answer format".to_string(), None, None)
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
                (matched, correct.clone(), None, None)
            } else {
                (false, "Invalid answer format".to_string(), None, None)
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
            (matched, canonical, None, None)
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
                (correct, canonical, None, None)
            } else {
                (false, "Invalid answer format".to_string(), None, None)
            }
        }

        // Code Ordering: compare submitted order and provide code lines
        (ChallengeType::Ordering, Submission::LineOrder(order)) => {
            if let Answer::Lines(correct_order) = &question.answer {
                let correct = order == correct_order;
                let code_lines: Vec<String> = question.code.lines().map(|l| l.to_string()).collect();

                // Build user's submitted lines in their order
                let user_lines: Vec<String> = order.iter()
                    .map(|&idx| code_lines.get(idx).cloned().unwrap_or_else(|| format!("???")))
                    .collect();

                // Build correct lines in proper order
                let correct_lines: Vec<String> = correct_order.iter()
                    .map(|&idx| code_lines.get(idx).cloned().unwrap_or_else(|| format!("???")))
                    .collect();

                let canonical = "See correct order below".to_string();
                (correct, canonical, Some(user_lines), Some(correct_lines))
            } else {
                (false, "Invalid answer format".to_string(), None, None)
            }
        }

        _ => (false, "Mismatched challenge type and submission".to_string(), None, None),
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
