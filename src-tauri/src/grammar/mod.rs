use crate::models::{GrammarExample, GrammarExercise, GrammarMistakeExplainResponse, GrammarTopic};

mod cap1;
mod cap2;

pub(super) fn ex(en: &str, vi: &str) -> GrammarExample {
    GrammarExample {
        en: en.to_string(),
        vi: vi.to_string(),
    }
}

pub(super) fn mcq(
    id: &str,
    prompt: &str,
    options: &[&str],
    correct: &str,
    explanation_vi: &str,
    grammar_point: &str,
) -> GrammarExercise {
    GrammarExercise {
        id: id.to_string(),
        kind: "mcq".to_string(),
        prompt: prompt.to_string(),
        options: options.iter().map(|s| s.to_string()).collect(),
        correct_answer: correct.to_string(),
        accepted_answers: vec![correct.to_string()],
        word_bank: vec![],
        explanation_vi: explanation_vi.to_string(),
        grammar_point: grammar_point.to_string(),
    }
}

pub(super) fn fill(
    id: &str,
    prompt: &str,
    correct: &str,
    alts: &[&str],
    explanation_vi: &str,
    grammar_point: &str,
) -> GrammarExercise {
    let mut accepted = vec![correct.to_string()];
    for a in alts {
        accepted.push(a.to_string());
    }
    GrammarExercise {
        id: id.to_string(),
        kind: "fill_blank".to_string(),
        prompt: prompt.to_string(),
        options: vec![],
        correct_answer: correct.to_string(),
        accepted_answers: accepted,
        word_bank: vec![],
        explanation_vi: explanation_vi.to_string(),
        grammar_point: grammar_point.to_string(),
    }
}

pub(super) fn err(
    id: &str,
    prompt: &str,
    options: &[&str],
    wrong_segment: &str,
    explanation_vi: &str,
    grammar_point: &str,
) -> GrammarExercise {
    GrammarExercise {
        id: id.to_string(),
        kind: "error_spot".to_string(),
        prompt: prompt.to_string(),
        options: options.iter().map(|s| s.to_string()).collect(),
        correct_answer: wrong_segment.to_string(),
        accepted_answers: vec![wrong_segment.to_string()],
        word_bank: vec![],
        explanation_vi: explanation_vi.to_string(),
        grammar_point: grammar_point.to_string(),
    }
}

pub(super) fn rew(
    id: &str,
    prompt: &str,
    correct: &str,
    alts: &[&str],
    word_bank: &[&str],
    explanation_vi: &str,
    grammar_point: &str,
) -> GrammarExercise {
    let mut accepted = vec![correct.to_string()];
    for a in alts {
        accepted.push(a.to_string());
    }
    GrammarExercise {
        id: id.to_string(),
        kind: "rewrite".to_string(),
        prompt: prompt.to_string(),
        options: vec![],
        correct_answer: correct.to_string(),
        accepted_answers: accepted,
        word_bank: word_bank.iter().map(|s| s.to_string()).collect(),
        explanation_vi: explanation_vi.to_string(),
        grammar_point: grammar_point.to_string(),
    }
}

/// Normalize an English grammar answer so contractions ("don't" vs "do not"),
/// smart apostrophes, extra spaces, case, and trailing punctuation compare consistently.
pub fn normalize_grammar_answer(input: &str) -> String {
    let cleaned = input
        .trim()
        .replace('’', "'")
        .replace('‘', "'")
        .to_lowercase();
    let trimmed_punct = cleaned.trim_end_matches(|c: char| matches!(c, '.' | '!' | '?'));

    let replacements = [
        ("can't", "cannot"),
        ("won't", "will not"),
        ("shan't", "shall not"),
        ("don't", "do not"),
        ("doesn't", "does not"),
        ("didn't", "did not"),
        ("isn't", "is not"),
        ("aren't", "are not"),
        ("wasn't", "was not"),
        ("weren't", "were not"),
        ("haven't", "have not"),
        ("hasn't", "has not"),
        ("hadn't", "had not"),
        ("wouldn't", "would not"),
        ("shouldn't", "should not"),
        ("couldn't", "could not"),
        ("mustn't", "must not"),
        ("i'm", "i am"),
        ("you're", "you are"),
        ("we're", "we are"),
        ("they're", "they are"),
        ("he's", "he is"),
        ("she's", "she is"),
        ("it's", "it is"),
        ("there's", "there is"),
        ("that's", "that is"),
        ("i've", "i have"),
        ("we've", "we have"),
        ("they've", "they have"),
        ("you've", "you have"),
        ("i'll", "i will"),
        ("you'll", "you will"),
        ("he'll", "he will"),
        ("she'll", "she will"),
        ("we'll", "we will"),
        ("they'll", "they will"),
        ("cannot", "cannot"),
        ("can not", "cannot"),
    ];

    let words: Vec<String> = trimmed_punct
        .split_whitespace()
        .map(|w| {
            let core = w.trim_matches(|c: char| matches!(c, ',' | ';'));
            for (short, expanded) in replacements {
                if core == short {
                    return expanded.to_string();
                }
            }
            core.to_string()
        })
        .collect();

    words.join(" ")
}

pub fn answers_match(user_answer: &str, accepted: &[String]) -> bool {
    let norm_user = normalize_grammar_answer(user_answer);
    if norm_user.is_empty() {
        return false;
    }
    accepted
        .iter()
        .any(|ans| normalize_grammar_answer(ans) == norm_user)
}

pub fn list_all_grammar_topics() -> Vec<GrammarTopic> {
    let mut all = Vec::new();
    all.extend(cap1::all_cap1_topics());
    all.extend(cap2::all_cap2_topics());
    all
}

pub fn list_grammar_topics(grade: Option<i32>) -> Vec<GrammarTopic> {
    let all = list_all_grammar_topics();
    match grade {
        Some(g) => all.into_iter().filter(|t| t.grade == g).collect(),
        None => all,
    }
}

pub fn find_grammar_topic(topic_id: &str) -> Option<GrammarTopic> {
    list_all_grammar_topics()
        .into_iter()
        .find(|t| t.id == topic_id)
}

pub fn offline_explain_grammar_mistake(
    topic_id: &str,
    prompt: &str,
    user_answer: &str,
    correct_answer: &str,
    base_explanation_vi: &str,
) -> GrammarMistakeExplainResponse {
    let topic = find_grammar_topic(topic_id);
    let formula_tip = topic
        .as_ref()
        .map(|t| t.formula_summary.clone())
        .unwrap_or_else(|| "Đọc kỹ dấu hiệu thì, chủ ngữ số ít/số nhiều và cấu trúc câu.".to_string());
    let memory_trick = topic
        .as_ref()
        .and_then(|t| t.common_mistakes_vi.first().cloned())
        .unwrap_or_else(|| "Gạch chân từ khóa thời gian và kiểm tra chia động từ theo chủ ngữ.".to_string());

    let shown_user = if user_answer.trim().is_empty() {
        "(chưa nhập đáp án)".to_string()
    } else {
        user_answer.trim().to_string()
    };

    let explanation_vi = if base_explanation_vi.trim().is_empty() {
        format!(
            "Với câu \"{}\", đáp án em chọn là \"{}\" chưa khớp quy tắc. Đáp án đúng là \"{}\". Hãy đối chiếu công thức chuẩn bên dưới nhé.",
            prompt, shown_user, correct_answer
        )
    } else {
        format!(
            "{} (Em đã chọn: \"{}\" → Đáp án đúng: \"{}\")",
            base_explanation_vi, shown_user, correct_answer
        )
    };

    GrammarMistakeExplainResponse {
        explanation_vi,
        formula_tip_vi: formula_tip,
        memory_trick_vi: memory_trick,
        provider_used: "offline".to_string(),
    }
}

pub fn generate_offline_grammar_drill(grade: i32, focus_topic: &str) -> Vec<GrammarExercise> {
    let topics = list_grammar_topics(Some(grade.clamp(1, 9)));
    let kw = focus_topic.trim().to_lowercase();

    let mut matched: Vec<GrammarExercise> = Vec::new();
    for t in &topics {
        let hit = kw.is_empty()
            || t.title.to_lowercase().contains(&kw)
            || t.title_vi.to_lowercase().contains(&kw)
            || t.exercises
                .iter()
                .any(|e| e.grammar_point.to_lowercase().contains(&kw));
        if hit {
            for e in &t.exercises {
                if matched.len() >= 5 {
                    break;
                }
                matched.push(e.clone());
            }
        }
    }

    if matched.len() < 5 {
        for t in topics {
            for e in t.exercises {
                if matched.iter().all(|m| m.id != e.id) {
                    matched.push(e);
                    if matched.len() >= 5 {
                        return matched;
                    }
                }
            }
        }
    }
    matched
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn covers_grades_1_to_9_with_rich_topics_and_exercises() {
        let all = list_all_grammar_topics();
        assert!(
            all.len() >= 40,
            "expected >= 40 grammar topics/exams, got {}",
            all.len()
        );

        let mut total_exercises = 0usize;
        let mut seen_kinds = HashSet::new();
        let mut seen_ids = HashSet::new();

        for g in 1..=9 {
            let for_grade: Vec<&GrammarTopic> = all.iter().filter(|t| t.grade == g).collect();
            let regular = for_grade.iter().filter(|t| !t.is_exam).count();
            let exams = for_grade.iter().filter(|t| t.is_exam).count();
            assert!(regular >= 4, "grade {} needs >= 4 topics, got {}", g, regular);
            assert!(exams >= 1, "grade {} needs >= 1 exam, got {}", g, exams);

            for t in for_grade {
                assert!(seen_ids.insert(t.id.clone()), "duplicate topic id {}", t.id);
                assert!(!t.formula_summary.trim().is_empty());
                assert!(!t.examples.is_empty());
                assert!(!t.exercises.is_empty());
                for ex in &t.exercises {
                    seen_kinds.insert(ex.kind.as_str());
                    total_exercises += 1;
                }
            }
        }

        assert!(
            total_exercises >= 300,
            "expected >= 300 exercises, got {}",
            total_exercises
        );
        for required_kind in ["mcq", "fill_blank", "error_spot", "rewrite"] {
            assert!(
                seen_kinds.contains(required_kind),
                "missing exercise kind {}",
                required_kind
            );
        }
    }

    #[test]
    fn normalizes_contractions_and_punctuation_fairly() {
        assert!(answers_match("don't", &["do not".into()]));
        assert!(answers_match("Do not!", &["don't".into()]));
        assert!(answers_match("I'm going to visit Hue.", &["I am going to visit Hue".into()]));
        assert!(answers_match("  can't  ", &["cannot".into()]));
        assert!(!answers_match("didn't", &["don't".into()]));
    }
}

