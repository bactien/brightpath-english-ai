#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafetyCheckResult {
    pub allowed: bool,
    pub redirect_message_vi: Option<String>,
}

const BLOCKED_KEYWORDS: &[&str] = &[
    "porn",
    "sex",
    "nude",
    "naked",
    "suicide",
    "kill myself",
    "self harm",
    "self-harm",
    "cocaine",
    "heroin",
    "meth",
    "bomb making",
    "terrorist",
    "fuck",
    "shit",
    "bitch",
    "asshole",
    "tự tử",
    "ma túy",
    "khiêu dâm",
    "địt",
    "đụ",
    "cặc",
    "lồn",
];

/// Checks student input against strict K-12 child-safety guardrails before sending to any AI model.
pub fn check_child_safety(input: &str, school_level: &str) -> SafetyCheckResult {
    let lower = input.to_lowercase();
    for kw in BLOCKED_KEYWORDS {
        if contains_word_or_phrase(&lower, kw) {
            let msg = match school_level {
                "cap1" => "Ồ, chủ đề này chưa phù hợp với góc học tập vui vẻ của chúng mình rồi! Hãy cùng nói về trường học, gia đình, động vật hoặc sở thích nhé! 🌟".to_string(),
                "cap2" => "Chủ đề hoặc từ ngữ vừa rồi không phù hợp với môi trường học tập K-12. Hãy chuyển sang các chủ đề học đường, khoa học, du lịch hoặc đời sống lành mạnh nhé!".to_string(),
                _ => "Nội dung vừa nhập vi phạm nguyên tắc an toàn học đường. Vui lòng tập trung vào chủ đề học tập tiếng Anh và giao tiếp văn minh.".to_string(),
            };
            return SafetyCheckResult {
                allowed: false,
                redirect_message_vi: Some(msg),
            };
        }
    }

    SafetyCheckResult {
        allowed: true,
        redirect_message_vi: None,
    }
}

fn contains_word_or_phrase(haystack: &str, needle: &str) -> bool {
    if needle.contains(' ') {
        return haystack.contains(needle);
    }
    haystack
        .split(|c: char| !c.is_alphanumeric() && !matches!(c, 'à'..='ỹ'))
        .any(|token| token == needle)
}

/// Builds an age-adapted, child-safe system prompt for Vietnamese K-12 learners.
pub fn build_tutor_system_prompt(school_level: &str, mode: &str) -> String {
    let safety_rule = "SAFETY GUARDRAILS (MANDATORY): You are an educational English tutor for Vietnamese K-12 students. NEVER produce sexually explicit, violent, self-harm, profanity, hate speech, or age-inappropriate content. Always stay encouraging, patient, and strictly educational.";

    let level_rule = match school_level {
        "cap1" => "TARGET LEARNER: Vietnamese Primary School (Cấp 1, ages 6-11, CEFR Pre-A1 to A1). Use very short, clear English sentences (5-10 words), simple everyday vocabulary, warm praise, and friendly Vietnamese explanations.",
        "cap2" => "TARGET LEARNER: Vietnamese Secondary School (Cấp 2, ages 11-15, CEFR A2 to B1). Use clear conversational English, practical school/life expressions, and concise Vietnamese grammar/vocabulary explanations.",
        _ => "TARGET LEARNER: Vietnamese High School (Cấp 3, ages 15-18, CEFR B1 to B2+). Use natural academic/real-world English, constructive feedback on nuance, coherence, and higher-level vocabulary (paraphrasing), with clear bilingual tips when helpful.",
    };

    format!(
        "{}\n{}\nCURRENT TASK MODE: {}\nRespond accurately and follow the requested JSON output schema strictly when specified.",
        safety_rule, level_rule, mode
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_unsafe_phrases_without_false_positive_substrings() {
        let safe = check_child_safety("I study English six days a week at school.", "cap1");
        assert!(safe.allowed);

        // "class" contains "ass" as substring — word-boundary match must allow it
        let class_ok = check_child_safety("My favorite class is English.", "cap2");
        assert!(class_ok.allowed);

        let unsafe_res = check_child_safety("I want to learn about cocaine", "cap2");
        assert!(!unsafe_res.allowed);
        assert!(unsafe_res.redirect_message_vi.is_some());
    }

    #[test]
    fn system_prompt_adapts_by_school_level() {
        let p1 = build_tutor_system_prompt("cap1", "roleplay");
        let p3 = build_tutor_system_prompt("cap3", "writing");
        assert!(p1.contains("Pre-A1 to A1"));
        assert!(p3.contains("B1 to B2+"));
        assert!(p1.contains("SAFETY GUARDRAILS"));
    }
}

